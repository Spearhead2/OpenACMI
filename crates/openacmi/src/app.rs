//! Application state and the per-frame update loop.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;

use acmi_core::{geo, ObjectHandle};
use acmi_io::{LoadJob, LoadOptions, RttClient, RttConfig, RttMessage};
use acmi_render::acmi_terrain::{Imagery, TileLoader, TileSource};
use acmi_render::wgpu;
use acmi_render::{
    Atmosphere, Stars, Camera, EarthImage, Frame, GridStyle, LineVertex, MeshLibrary, Renderer, RendererConfig, TerrainConfig,
    TerrainStats,
};
use eframe::egui_wgpu;
use glam::DVec3;

use crate::camera_controller::{CameraController, CameraMode, TrackTarget};
use crate::mission::Mission;
use crate::config::Settings;
use crate::palette::Palette;
use crate::scene::{Scene, SceneInputs};
use crate::session::{Session, Source};
use crate::ui::{self, UiState};
use crate::{export, sun, Args};

pub struct App {
    pub(crate) settings: Settings,
    settings_path: Option<PathBuf>,
    pub(crate) session: Session,
    pub(crate) palette: Palette,
    pub(crate) meshes: MeshLibrary,
    assets: PathBuf,
    /// Air-defence systems and their ranges.
    pub(crate) threats: crate::threats::Database,
    /// Cross-section of a threat ring's wall, from the bundled model.
    threat_profile: crate::threats::Profile,
    /// The sites the rings were last built for, and what they depended on.
    pub(crate) threat_sites: Vec<crate::threats::Site>,
    threat_key: Option<u64>,
    /// When the primary object was within reach of air defences, and what
    /// that was worked out from.
    exposure: (Option<u64>, crate::threats::Exposure),
    /// `--hover`: an object treated as under the pointer.
    pub(crate) forced_hover: Option<ObjectHandle>,
    /// Checks for and installs new releases.
    pub(crate) updater: crate::update::Updater,
    /// Folder the user's own models and colours were read from.
    pub(crate) user_data: PathBuf,
    /// Number of model files found in [`Self::user_data`].
    pub(crate) user_models: usize,

    render_state: Option<egui_wgpu::RenderState>,
    renderer: Option<Renderer>,
    /// The renderer's output as an egui texture.
    scene_texture: Option<egui::TextureId>,
    pub(crate) scene: Scene,
    pub(crate) camera: Camera,
    pub(crate) controller: CameraController,

    /// Steerpoints and lines from a pilot's file, drawn over the world.
    pub(crate) mission: Option<Mission>,
    /// A target lock is on screen, so the view keeps moving while paused.
    pub(crate) locks_shown: bool,
    pub(crate) load_job: Option<LoadJob>,
    pub(crate) rtt: Option<RttClient>,
    earth_image: Option<Receiver<image::ImageResult<EarthImage>>>,

    pub(crate) ui: UiState,
    window_title: String,
    args: Args,
    /// Frames drawn since the scene last changed for a reason other than time.
    pub(crate) settled_frames: u32,
    /// The settings the running terrain layer was started with. Tiles are
    /// shaped and coloured as they load, so a change means starting over.
    terrain_applied: Option<crate::config::Terrain>,
    /// A slider is being dragged or text typed: not the moment to restart
    /// anything expensive over a half-made change.
    editing: bool,
    /// Frames drawn since startup.
    frame_count: u64,
    started: std::time::Instant,
    screenshot_done: Arc<AtomicBool>,
    screenshot_requested: bool,
    /// The startup update check has not been made yet.
    update_check_pending: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        let settings_path = Settings::default_path();
        let settings = settings_path.as_deref().map(Settings::load).unwrap_or_default();
        let assets = find_assets_dir();
        // What an update of the previous run left behind can go now.
        crate::update::clean_up();
        let updater = crate::update::Updater::new(args.pretend_version);
        let user_data = user_data_dir(&settings);
        log::info!("assets: {}, user data: {}", assets.display(), user_data.display());

        let (palette, meshes, user_models) = load_content(&assets, &user_data);
        // The user's own systems: beside the settings, or with their models.
        let own = [settings_path.as_deref().and_then(Path::parent).map(|folder| folder.join("threats.toml")), Some(user_data.join("threats.toml"))];
        let own: Vec<&Path> = own.iter().flatten().map(PathBuf::as_path).collect();
        let threats = crate::threats::Database::load(&assets.join("threats.toml"), &own);
        let threat_profile = acmi_render::mesh::load_model(&assets.join("meshes").join("Core.ThreatRing.obj"))
            .ok()
            .and_then(|mesh| crate::threats::Profile::from_mesh(&mesh))
            .unwrap_or_default();

        let mut settings = settings;
        if let Some(theme) = args.theme {
            settings.general.theme = theme;
        }
        cc.egui_ctx.set_theme(settings.general.theme.preference());
        let render_state = cc.wgpu_render_state.clone();
        let mut earth_image = None;
        let renderer = render_state.as_ref().map(|state| {
            let borders = std::fs::read(assets.join("borders.bin")).unwrap_or_else(|err| {
                log::warn!("country borders unavailable: {err}");
                Vec::new()
            });
            let config = RendererConfig {
                msaa_samples: if settings.general.antialiasing { 4 } else { 1 },
                grid: GridStyle {
                    lat_step_deg: settings.grid.lat_step_deg,
                    lon_step_deg: settings.grid.lon_step_deg,
                    color: settings.grid.color.0,
                    equator_color: settings.grid.equator_color.0,
                    fine_step_deg: settings.grid.fine_step_deg,
                    fine_color: settings.grid.fine_color.0,
                },
                border_color: settings.borders.color.0,
            };
            earth_image = Some(spawn_earth_loader(&settings, &assets, Renderer::max_texture_width(&state.device), &cc.egui_ctx));
            let mut renderer = Renderer::new(&state.device, &state.queue, &config, &borders);
            match std::fs::read(assets.join("stars.bin")).ok().and_then(|bytes| acmi_render::stars::parse_catalogue(&bytes)) {
                Some(stars) => renderer.set_stars(&state.device, &stars),
                None => log::warn!("star catalogue unavailable: the sky will have no stars"),
            }
            renderer
        });
        if renderer.is_none() {
            log::error!("no wgpu render state: the 3D view is unavailable");
        }

        let mut app = Self {
            controller: CameraController::new(&settings.camera),
            settings,
            settings_path,
            session: Session::default(),
            palette,
            meshes,
            assets,
            threats,
            threat_profile,
            threat_sites: Vec::new(),
            threat_key: None,
            exposure: (None, crate::threats::Exposure::default()),
            forced_hover: None,
            updater,
            user_data,
            user_models,
            render_state,
            renderer,
            scene_texture: None,
            scene: Scene::default(),
            camera: Camera::default(),
            mission: None,
            locks_shown: false,
            load_job: None,
            rtt: None,
            earth_image,
            ui: UiState::default(),
            window_title: String::new(),
            args,
            settled_frames: 0,
            terrain_applied: None,
            editing: false,
            frame_count: 0,
            started: std::time::Instant::now(),
            screenshot_done: Arc::new(AtomicBool::new(false)),
            screenshot_requested: false,
            update_check_pending: true,
        };
        app.ui.preferences_open = app.args.preferences;
        app.ui.threat_editor.open = app.args.threat_database;
        ui::preferences::EXPAND_ALL.store(app.args.preferences, Ordering::Relaxed);
        if let Some(path) = app.args.file.clone() {
            app.load_file(path);
        }
        if let Some(path) = app.args.dtc.take() {
            let prompt = ui::import::ImportPrompt::new(path, (0.0, 0.0));
            match app.args.theater.take() {
                Some(name) => prompt.with_theater(&name).load(&mut app),
                // Without a theatre, the question is left on screen.
                None => app.ui.import = Some(prompt),
            }
        }
        app
    }

    // ── Files ────────────────────────────────────────────────────────────────

    pub(crate) fn load_file(&mut self, path: PathBuf) {
        self.disconnect();
        // Absolute, so the recent-files entry works from any directory.
        let path = std::path::absolute(&path).unwrap_or(path);
        let options = LoadOptions { keep_every_nth: self.settings.loading.keep_every_nth_frame.max(1) };
        self.load_job = Some(LoadJob::spawn(path, options));
    }

    /// Opens a file dropped on the window. A recording loads at once; for
    /// anything else the user is asked what it is.
    pub(crate) fn open_dropped(&mut self, path: PathBuf) {
        let name = path.file_name().map(|name| name.to_string_lossy().to_lowercase()).unwrap_or_default();
        if [".acmi", ".zip", ".txt"].iter().any(|ending| name.ends_with(ending)) {
            self.load_file(path);
        } else {
            self.ask_about(path);
        }
    }

    fn ask_about(&mut self, path: PathBuf) {
        let (latitude, longitude, _) = geo::world_to_geo(self.camera.eye);
        self.ui.import = Some(ui::import::ImportPrompt::new(path, (latitude, longitude)));
    }

    pub(crate) fn import_mission_dialog(&mut self) {
        let picked = rfd::FileDialog::new()
            .set_title("Falcon BMS callsign.ini")
            .add_filter("Falcon BMS pilot files", &["ini"])
            .add_filter("All files", &["*"])
            .pick_file();
        if let Some(path) = picked {
            self.ask_about(path);
        }
    }

    /// Draws the steerpoints, lines and preplanned threats of a Falcon BMS
    /// `callsign.ini`, in place of any loaded before.
    pub(crate) fn load_mission(&mut self, path: &Path, text: &str, theater: &acmi_io::falcon::Theater) {
        let dtc = acmi_io::falcon::parse_dtc(text);
        if dtc.is_empty() {
            self.ui.error = Some(format!("{} has no steerpoints, lines or preplanned threats set.", path.display()));
            return;
        }
        let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
        let mission = Mission::from_dtc(&dtc, theater, name);
        log::info!("mission data from {}: {} marks in {}", path.display(), mission.marks.len(), mission.theater);
        // With nothing else to look at, look at it.
        if let (true, Some((latitude, longitude))) = (self.session.recording.is_empty() && self.load_job.is_none(), mission.centre()) {
            self.controller.focus_on(latitude, longitude, 400_000.0);
        }
        self.mission = Some(mission);
        self.settled_frames = 0;
    }

    /// Stands the mission's marks and lines on the ground as it is now.
    /// Terrain keeps arriving, so this is done again every so often.
    fn refresh_mission(&mut self) {
        const EVERY_FRAMES: u64 = 20;
        let due = self.mission.as_ref().is_some_and(|mission| mission.visible && (mission.mark_positions.is_empty() || self.frame_count.is_multiple_of(EVERY_FRAMES)));
        if !due {
            return;
        }
        if let Some(mut mission) = self.mission.take() {
            mission.rebuild(&|latitude, longitude| self.terrain_height(latitude, longitude));
            self.mission = Some(mission);
        }
    }

    /// Switches the interface between light, dark and the system's choice.
    pub(crate) fn set_theme(&mut self, ctx: &egui::Context, theme: crate::config::Theme) {
        self.settings.general.theme = theme;
        ctx.set_theme(theme.preference());
        self.save_settings();
    }

    pub(crate) fn open_file_dialog(&mut self) {
        let picked = rfd::FileDialog::new()
            .set_title("Open ACMI recording")
            .add_filter("ACMI recordings", &["acmi", "zip", "txt"])
            .add_filter("All files", &["*"])
            .pick_file();
        if let Some(path) = picked {
            self.load_file(path);
        }
    }

    /// Asks for the folder holding the user's models and switches to it.
    pub(crate) fn model_folder_dialog(&mut self) {
        let mut dialog = rfd::FileDialog::new().set_title("Folder with 3D models (.glb / .obj)");
        if self.user_data.is_dir() {
            dialog = dialog.set_directory(&self.user_data);
        }
        if let Some(folder) = dialog.pick_folder() {
            self.set_user_data_dir(folder);
        }
    }

    /// Reads models and colours from `folder` from now on, and remembers it.
    pub(crate) fn set_user_data_dir(&mut self, folder: PathBuf) {
        let (palette, meshes, user_models) = load_content(&self.assets, &folder);
        (self.palette, self.meshes, self.user_models) = (palette, meshes, user_models);
        self.settings.general.user_data_dir = folder.to_string_lossy().into_owned();
        self.user_data = folder;
        // Objects already on screen pick their models again.
        self.scene.forget_models();
        self.settled_frames = 0;
        // Saved at once rather than on exit, so a crash cannot lose it.
        self.save_settings();
    }

    pub(crate) fn save_file_dialog(&mut self) {
        let picked = rfd::FileDialog::new()
            .set_title("Save recording")
            .add_filter("Compressed ACMI (*.zip.acmi)", &["zip.acmi"])
            .add_filter("ACMI text (*.acmi)", &["acmi"])
            .set_file_name("recording.zip.acmi")
            .save_file();
        let Some(path) = picked else { return };
        let compress = path.to_string_lossy().to_lowercase().ends_with(".zip.acmi");
        match acmi_io::save_file(&self.session.recording, &path, compress) {
            Ok(()) => log::info!("saved {}", path.display()),
            Err(err) => self.ui.error = Some(format!("Could not save {}:\n{err}", path.display())),
        }
    }

    pub(crate) fn export_telemetry_dialog(&mut self) {
        let Some(handle) = self.session.primary else { return };
        let name = self.session.recording.object(handle).name().replace(['/', '\\', ':'], "-");
        let picked = rfd::FileDialog::new()
            .set_title("Export telemetry of the primary object")
            .add_filter("CSV", &["csv"])
            .set_file_name(format!("{}.csv", if name.is_empty() { "telemetry" } else { &name }))
            .save_file();
        if let Some(path) = picked {
            if let Err(err) = export::telemetry_csv(&self.session.recording, handle, &path) {
                self.ui.error = Some(format!("Could not export to {}:\n{err}", path.display()));
            }
        }
    }

    // ── Real-time telemetry ──────────────────────────────────────────────────

    pub(crate) fn connect(&mut self) {
        let connection = &self.settings.connection;
        self.load_job = None;
        self.rtt = Some(RttClient::connect(RttConfig {
            host: connection.host.trim().to_owned(),
            port: connection.port,
            client_name: connection.client_name.clone(),
            password: connection.password.clone(),
        }));
    }

    pub(crate) fn disconnect(&mut self) {
        self.rtt = None;
        self.session.timeline.follow_live = false;
    }

    // ── Selection ────────────────────────────────────────────────────────────

    /// World pose of the primary object at the displayed time.
    pub(crate) fn track_target(&self) -> Option<TrackTarget> {
        let object = self.session.recording.get(self.session.primary?)?;
        let pose = object.pose_at(self.session.timeline.time)?;
        let position = pose.world_position();
        Some(TrackTarget {
            position,
            rotation: geo::orientation(position, pose.heading as f64, pose.pitch as f64, pose.roll as f64),
        })
    }

    pub(crate) fn select_primary(&mut self, handle: Option<ObjectHandle>) {
        self.session.primary = handle;
        // Picking something from the globe view is a request to look at it.
        if handle.is_some() && self.controller.mode() == CameraMode::Global {
            self.set_camera_mode(CameraMode::Tracking);
        }
    }

    pub(crate) fn set_camera_mode(&mut self, mode: CameraMode) {
        self.controller.set_mode(mode, &self.camera, &self.settings.camera);
    }

    /// Points the global camera at the area the recording takes place in.
    fn frame_recording(&mut self) {
        let recording = &self.session.recording;
        let positions: Vec<DVec3> =
            recording.objects().iter().filter(|o| !o.track.is_empty()).take(2000).map(|o| o.track.world_position(0)).collect();
        if positions.is_empty() {
            return;
        }
        let centre = positions.iter().sum::<DVec3>() / positions.len() as f64;
        let (lat, lon, _) = geo::world_to_geo(centre);
        let extent = positions.iter().map(|p| p.distance(centre)).fold(0.0, f64::max);
        self.controller.focus_on(lat, lon, (extent * 2.5).clamp(50_000.0, 6.0e6));
        self.set_camera_mode(CameraMode::Global);
    }

    // ── Background work ──────────────────────────────────────────────────────

    fn poll_background(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.load_job {
            match job.poll() {
                Some(Ok(loaded)) => {
                    let path = job.path().to_owned();
                    self.settings.recent_files.add(&path);
                    self.save_settings();
                    self.session.open(loaded.recording, Source::File(path));
                    self.load_job = None;
                    self.frame_recording();
                    self.apply_startup_args();
                }
                Some(Err(err)) => {
                    self.ui.error = Some(format!("Could not load {}:\n{err}", job.path().display()));
                    self.load_job = None;
                }
                None => ctx.request_repaint(),
            }
        }

        if let Some(rtt) = &self.rtt {
            let mut received = false;
            while let Some(message) = rtt.try_recv() {
                received = true;
                match message {
                    RttMessage::StreamStarted => {
                        let label = format!("{}:{}", rtt.config().host, rtt.config().port);
                        self.session.begin_live(label, self.settings.connection.clear_on_connect);
                    }
                    RttMessage::Lines(lines) => self.session.feed_live(&lines),
                }
            }
            if received {
                self.settled_frames = 0;
            }
            // Keep polling the socket thread even when the UI is otherwise idle.
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }

        if let Some(receiver) = &self.earth_image {
            if let Ok(result) = receiver.try_recv() {
                match (result, &self.render_state, &mut self.renderer) {
                    (Ok(image), Some(state), Some(renderer)) => renderer.set_earth_texture(&state.device, &state.queue, &image),
                    (Err(err), ..) => log::warn!("Earth map unavailable: {err}"),
                    _ => {}
                }
                self.earth_image = None;
                self.settled_frames = 0;
            }
        }
    }

    /// Applies `--seek` / `--track` / `--secondary` once the startup file has loaded.
    fn apply_startup_args(&mut self) {
        if let Some(time) = self.args.seek.take() {
            self.session.timeline.seek(time, self.session.recording.time_range());
        }
        if let Some(id) = self.args.hover.take() {
            self.forced_hover = self.session.recording.find(id);
        }
        if let Some(id) = self.args.track.take() {
            let handle = self.session.recording.find(id);
            self.select_primary(handle);
        }
        if let Some(handle) = self.args.edit.take().and_then(|id| self.session.recording.find(id)) {
            self.ui.edit_object = ui::edit_object::EditObject::open(self, handle);
        }
        if std::mem::take(&mut self.args.cockpit) {
            self.set_camera_mode(CameraMode::Cockpit);
        }
        if let Some([yaw, pitch, scale]) = self.args.look.take() {
            self.controller.set_cockpit_view(yaw, pitch, scale);
        }
        if let Some(id) = self.args.secondary.take() {
            self.session.secondary = self.session.recording.find(id);
        }
    }

    // ── Terrain ──────────────────────────────────────────────────────────────

    /// Ground height in metres at a location, where terrain is loaded and shown.
    pub(crate) fn terrain_height(&self, latitude: f64, longitude: f64) -> Option<f64> {
        if !self.settings.terrain.enabled {
            return None;
        }
        self.renderer.as_ref()?.terrain_height(latitude, longitude).map(f64::from)
    }

    pub(crate) fn terrain_stats(&self) -> Option<TerrainStats> {
        self.renderer.as_ref()?.terrain_stats().filter(|_| self.settings.terrain.enabled)
    }

    /// Whether terrain for the current view is still streaming in.
    pub(crate) fn terrain_busy(&self) -> bool {
        self.settings.terrain.enabled && self.renderer.as_ref().is_some_and(Renderer::terrain_busy)
    }

    pub(crate) fn save_settings(&self) {
        if let Some(path) = &self.settings_path {
            self.settings.save(path);
        }
    }

    // ── Rendering ────────────────────────────────────────────────────────────

    /// Renders the 3D view at `size` (in points) and returns the texture to show.
    pub(crate) fn render_scene(&mut self, size: egui::Vec2, pixels_per_point: f32) -> Option<egui::TextureId> {
        let threat_rings = self.update_threat_rings();
        let state = self.render_state.as_ref()?;
        let renderer = self.renderer.as_mut()?;
        let (device, queue) = (&state.device, &state.queue);

        // Terrain starts on first use, so a disabled layer costs nothing.
        let terrain = &self.settings.terrain;
        if renderer.has_terrain() && !self.editing && self.terrain_applied.as_ref() != Some(terrain) {
            renderer.disable_terrain();
        }
        if terrain.enabled && !renderer.has_terrain() {
            let cache_dir = terrain.resolved_cache_dir();
            match &cache_dir {
                Some(dir) => log::info!("terrain cache: {}", dir.display()),
                None => log::warn!("no cache directory available: terrain tiles will not be kept"),
            }
            let source = TileSource::new(terrain.url_template.clone(), cache_dir, terrain.online);
            let config = TerrainConfig {
                max_zoom: terrain.max_zoom,
                pixels_per_texel: terrain.pixels_per_sample.clamp(0.5, 8.0),
                exaggeration: terrain.vertical_exaggeration.clamp(0.1, 20.0),
                ..Default::default()
            };
            let imagery = terrain.imagery.then(|| {
                let cache_dir = terrain.resolved_imagery_cache_dir();
                if let Some(dir) = &cache_dir {
                    log::info!("imagery cache: {}", dir.display());
                }
                let source = TileSource::new(terrain.imagery_url_template.clone(), cache_dir, terrain.online);
                Imagery::new(source, terrain.imagery_max_zoom.clamp(1, 20), terrain.imagery_relief).with_tone(
                    terrain.imagery_brightness,
                    terrain.imagery_saturation,
                    terrain.imagery_gamma,
                )
            });
            self.terrain_applied = Some(terrain.clone());
            let loader = TileLoader::new(source, imagery, terrain.palette(), terrain.download_threads.clamp(1, 16));
            renderer.enable_terrain(device, queue, loader, config);
        }

        let pixels = (size * pixels_per_point).round();
        if renderer.resize(device, pixels.x.max(1.0) as u32, pixels.y.max(1.0) as u32) {
            let view = renderer.color_view()?;
            let mut egui_renderer = state.renderer.write();
            match self.scene_texture {
                Some(id) => egui_renderer.update_egui_texture_from_wgpu_texture(device, view, wgpu::FilterMode::Linear, id),
                None => self.scene_texture = Some(egui_renderer.register_native_texture(device, view, wgpu::FilterMode::Linear)),
            }
        }

        let time = self.session.timeline.time;
        let recording = &self.session.recording;
        let hidden = self.session.primary.filter(|_| self.controller.mode() == CameraMode::Cockpit);
        let inputs = SceneInputs {
            recording,
            generation: self.session.generation(),
            time,
            camera: &self.camera,
            viewport_height: size.y,
            palette: &self.palette,
            settings: &self.settings,
            meshes: &self.meshes,
            hidden,
            highlighted: self.ui.hovered,
        };
        self.scene.update(&inputs, renderer, device, queue);
        if let Some(rings) = &threat_rings {
            renderer.set_ground_markings(device, queue, &rings.lines, &rings.bands, &rings.walls);
        }

        // Line between the primary and secondary objects.
        let mut overlay = Vec::new();
        if let (Some(a), Some(b)) = (self.session.primary, self.session.secondary) {
            // Only between two objects that are both in the world right now.
            let position = |h: ObjectHandle| recording.get(h).filter(|object| object.is_active_at(time))?.pose_at(time).map(|pose| pose.world_position());
            if let (Some(a), Some(b), true) = (position(a), position(b), a != b) {
                let color = self.settings.objects.relation_line_color.0;
                overlay.extend([LineVertex::new(a, color), LineVertex::new(b, color)]);
            }
        }

        if let Some(mission) = self.mission.as_ref().filter(|mission| mission.visible) {
            overlay.extend_from_slice(&mission.lines);
        }
        // Target locks: dashes flowing from each object to what it has locked.
        self.locks_shown = false;
        if self.settings.objects.show_locks {
            let pairs = crate::locks::active(recording, &self.scene.visible, time);
            let view = crate::locks::View { camera: &self.camera, viewport_height: size.y, clock: self.started.elapsed().as_secs_f64() };
            overlay.extend(crate::locks::lines(&pairs, recording, &self.scene.visible, &self.palette, &view));
            self.locks_shown = !pairs.is_empty();
        }

        let lighting = &self.settings.lighting;
        let recorded = recording.absolute_time(time).filter(|_| lighting.follow_recording_time);
        let (sun_lat, sun_lon) = match recorded {
            Some(utc) => sun::subsolar_point(utc),
            None => (lighting.sun_latitude_deg as f64, lighting.sun_longitude_deg as f64),
        };
        // With the sun placed by hand there is no date to turn the sky to.
        let sky_rotation = sun::sky_rotation(recorded.unwrap_or(sun::Y2000));
        let earth = &self.settings.earth;
        renderer.render(
            device,
            queue,
            &Frame {
                camera: &self.camera,
                clear_color: self.settings.general.background.rgb_f32(),
                sun_direction: sun::direction(sun_lat, sun_lon),
                ambient: lighting.ambient.clamp(0.0, 1.0),
                lighting: lighting.enabled,
                show_grid: self.settings.grid.show,
                show_fine_grid: self.camera.eye.length() - geo::EARTH_RADIUS_M < self.settings.grid.fine_below_altitude_m,
                show_borders: self.settings.borders.show,
                show_trails: self.settings.trails.show,
                show_terrain: self.settings.terrain.enabled,
                atmosphere: earth
                    .show_atmosphere
                    .then_some(Atmosphere { density: earth.atmosphere_strength, exposure: earth.atmosphere_exposure }),
                instances: &self.scene.instances,
                overlay_lines: &overlay,
                stars: earth.show_stars.then_some(Stars { rotation: sky_rotation, brightness: earth.star_brightness }),
            },
        );
        self.scene_texture
    }

    /// Where the user's own air-defence systems are saved: beside the settings.
    pub(crate) fn threats_path(&self) -> Option<PathBuf> {
        Some(self.settings_path.as_deref()?.parent()?.join("threats.toml"))
    }

    /// Writes the user's own air-defence systems to their file.
    pub(crate) fn save_threats(&mut self) {
        let Some(path) = self.threats_path() else { return };
        let written = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::write(&path, self.threats.own_file()));
        if let Err(err) = written {
            self.ui.error = Some(format!("Cannot save your air-defence systems to {}: {err}", path.display()));
        }
    }

    /// When the primary object was within reach of the other sides' air
    /// defences. Nothing while threat rings, or their marks on the timeline,
    /// are switched off.
    pub(crate) fn exposure(&mut self) -> &crate::threats::Exposure {
        use std::hash::{Hash, Hasher};
        let (session, settings) = (&self.session, &self.settings.threats);
        let primary = session.primary.filter(|_| settings.show && settings.timeline);
        // A live recording grows all the time: look again every few seconds.
        let end = session.recording.time_range().map(|(_, end)| if session.is_live() { (end / 5.0).floor() } else { end });
        let mut hasher = rustc_hash::FxHasher::default();
        (primary.map(|handle| handle.index()), session.generation(), session.recording.revision(), self.threats.revision()).hash(&mut hasher);
        (&settings.hidden_coalitions, end.map(f64::to_bits)).hash(&mut hasher);
        let key = hasher.finish();
        if self.exposure.0 != Some(key) {
            let exposure = primary.map(|primary| crate::threats::exposure(&self.threats, &session.recording, &self.palette, primary, &settings.hidden_coalitions));
            self.exposure = (Some(key), exposure.unwrap_or_default());
        }
        &self.exposure.1
    }

    /// The threat rings, when the sites, the settings or the terrain under
    /// them changed since they were last built.
    fn update_threat_rings(&mut self) -> Option<crate::threats::Geometry> {
        use std::hash::{Hash, Hasher};
        let time = self.session.timeline.time;
        let settings = &self.settings.threats;
        let sites = if settings.show {
            crate::threats::sites(&self.threats, &self.session.recording, &self.palette, time)
        } else {
            Vec::new()
        };
        let selected: Vec<usize> = [self.session.primary, self.session.secondary].into_iter().flatten().map(|handle| handle.index()).collect();
        // Terrain arrives in pieces; rings settle on it as it does.
        let terrain = self.renderer.as_ref().and_then(|renderer| renderer.terrain_stats()).map(|stats| stats.loaded);

        let mut hasher = rustc_hash::FxHasher::default();
        for site in &sites {
            (&site.system, &site.coalition, site.latitude.to_bits(), site.longitude.to_bits()).hash(&mut hasher);
            (site.engagement_m.map(f64::to_bits), site.detection_m.map(f64::to_bits), site.color).hash(&mut hasher);
        }
        (settings.ranges as u8, settings.style as u8, &settings.hidden_coalitions, settings.selected_only, settings.opacity.to_bits()).hash(&mut hasher);
        settings.merge_detection.hash(&mut hasher);
        (settings.selected_only.then_some(&selected), terrain, self.settings.terrain.enabled, self.threats.revision()).hash(&mut hasher);
        // Only a pointer over a site's own objects changes the rings.
        let highlighted = self.ui.hovered.map(|handle| handle.index()).filter(|object| sites.iter().any(|site| site.members.contains(object)));
        highlighted.hash(&mut hasher);
        let key = hasher.finish();
        self.threat_sites = sites;
        if self.threat_key == Some(key) {
            return None;
        }
        self.threat_key = Some(key);
        log::debug!("threat rings: {} sites", self.threat_sites.len());
        for site in &self.threat_sites {
            log::debug!("  {} ({}) at {:.3}, {:.3}: engagement {:?} m, detection {:?} m, {} objects", site.system, site.coalition, site.latitude, site.longitude, site.engagement_m, site.detection_m, site.members.len());
        }

        let ground = |latitude: f64, longitude: f64| self.terrain_height(latitude, longitude);
        Some(crate::threats::geometry(&self.threat_sites, settings, &selected, highlighted, &self.threat_profile, &ground))
    }

    // ── Frame ────────────────────────────────────────────────────────────────

    fn handle_global_input(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.first().map(|file| file.path().to_owned()));
        if let Some(path) = dropped.filter(|p| !p.as_os_str().is_empty()) {
            self.open_dropped(path);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.open_file_dialog();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) && !self.session.recording.is_empty() {
            self.save_file_dialog();
        }
    }

    fn update_window_title(&mut self, ctx: &egui::Context) {
        let session = self.session.title();
        let title = if session.is_empty() { "OpenACMI".to_owned() } else { format!("OpenACMI - {session}") };
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
    }

    /// Checks for an update once, at the first frame, if the user wants that.
    fn handle_updates(&mut self, ctx: &egui::Context) {
        if !std::mem::take(&mut self.update_check_pending) {
            // `--update-now`: do not wait for the button.
            if self.args.update_now && !self.updater.busy() {
                self.args.update_now = false;
                if let crate::update::Status::Available(release) = self.updater.status() {
                    self.updater.install(ctx, release);
                }
            }
            return;
        }
        if self.settings.general.check_for_updates {
            self.updater.check(ctx);
        }
    }

    /// Starts the program again and closes this one: after an update.
    pub(crate) fn restart(&mut self, ctx: &egui::Context) {
        self.save_settings();
        if crate::update::restart() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            self.ui.error = Some("OpenACMI could not restart itself. Close it and open it again to use the new version.".to_owned());
        }
    }

    /// `--screenshot`: once nothing is loading any more, capture the window and quit.
    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        const SETTLE_FRAMES: u32 = 10;
        let Some(path) = self.args.screenshot.clone() else { return };
        if self.screenshot_done.load(Ordering::Relaxed) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        ctx.request_repaint();
        let updating = self.updater.busy() || self.update_check_pending || self.args.update_now;
        let busy = self.load_job.is_some() || self.earth_image.is_some() || self.terrain_busy() || updating;
        self.frame_count += 1;
        self.settled_frames = if busy { 0 } else { self.settled_frames + 1 };
        if self.settled_frames >= SETTLE_FRAMES && !self.screenshot_requested {
            self.screenshot_requested = true;
            log::info!("scene settled after {} frames in {:.1?}", self.frame_count, self.started.elapsed());
            let done = Arc::clone(&self.screenshot_done);
            let wake = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                let (width, height) = (image.width() as u32, image.height() as u32);
                match image::save_buffer(&path, image.as_raw(), width, height, image::ColorType::Rgba8) {
                    Ok(()) => log::info!("screenshot saved to {}", path.display()),
                    Err(err) => log::error!("cannot save screenshot: {err}"),
                }
                done.store(true, Ordering::Relaxed);
                wake.request_repaint();
            })));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.editing = ctx.input(|input| input.pointer.any_down()) || ctx.egui_wants_keyboard_input();
        self.poll_background(&ctx);
        self.handle_global_input(&ctx);
        self.refresh_mission();

        egui::Panel::top("menu").show(ui, |ui| ui::menu::show(self, ui));
        if self.settings.panels.track_selection {
            egui::Panel::top("tracks").show(ui, |ui| ui::toolbar::show(self, ui));
        }
        egui::Panel::bottom("timeline").show(ui, |ui| ui::timeline_bar::show(self, ui));
        ui::panels::show_docks(self, ui);
        egui::CentralPanel::no_frame().show(ui, |ui| ui::viewport::show(self, ui));
        ui::dialogs::show(self, &ctx);

        self.handle_updates(&ctx);
        self.update_window_title(&ctx);
        self.handle_screenshot(&ctx);
    }

    fn on_exit(&mut self) {
        self.save_settings();
    }
}

/// Finds the bundled `assets` directory: `OPENACMI_ASSETS` if set, else the
/// nearest `assets` folder beside or above the executable. That is next to
/// it when installed, and the repository's when run through cargo (whose
/// executables sit in `target/<profile>/`).
fn find_assets_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("OPENACMI_ASSETS").map(PathBuf::from).filter(|dir| dir.is_dir()) {
        return dir;
    }
    let exe = std::env::current_exe().ok();
    let beside = exe.as_deref().and_then(Path::parent);
    beside
        .into_iter()
        .flat_map(Path::ancestors)
        .take(4)
        .map(|dir| dir.join("assets"))
        .find(|dir| dir.join("acmi_colors.json").is_file())
        .unwrap_or_else(|| PathBuf::from("assets"))
}

/// Loads colour schemes and indexes models: the bundled set, then the user's,
/// which override it. Returns the number of user model files found.
///
/// Models are looked for in `meshesobj` and `meshes` inside `user_data` and
/// directly in it, so either the data folder or a folder of models can be given.
fn load_content(assets: &Path, user_data: &Path) -> (Palette, MeshLibrary, usize) {
    let mut palette = Palette::default();
    palette.load_file(&assets.join("acmi_colors.json"));
    if user_data.join("acmi_colors.json").is_file() {
        palette.load_file(&user_data.join("acmi_colors.json"));
    }

    let mut meshes = MeshLibrary::default();
    let bundled = meshes.scan_dir(&assets.join("meshes"));
    let user = meshes.scan_dir(user_data) + meshes.scan_dir(&user_data.join("meshesobj")) + meshes.scan_dir(&user_data.join("meshes"));
    log::info!("models: {bundled} bundled, {user} from {}", user_data.display());
    (palette, meshes, user)
}

/// Folder holding the user's own models and colour schemes.
fn user_data_dir(settings: &Settings) -> PathBuf {
    if !settings.general.user_data_dir.is_empty() {
        return PathBuf::from(&settings.general.user_data_dir);
    }
    if let Some(dir) = std::env::var_os("OPENACMI_DATA_DIR") {
        return PathBuf::from(dir);
    }
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join("data"))).unwrap_or_else(|| PathBuf::from("data"))
}

/// Decodes the Earth map on a worker thread; the UI is woken when it is ready.
fn spawn_earth_loader(
    settings: &Settings,
    assets: &Path,
    device_limit: u32,
    ctx: &egui::Context,
) -> Receiver<image::ImageResult<EarthImage>> {
    let path = match settings.earth.texture.as_str() {
        "" => assets.join("textures/world_map.png"),
        custom => PathBuf::from(custom),
    };
    let max_width = settings.earth.texture_max_width.min(device_limit);
    let (tx, rx) = mpsc::channel();
    let ctx = ctx.clone();
    std::thread::Builder::new()
        .name("earth-texture".into())
        .spawn(move || {
            let started = std::time::Instant::now();
            let result = acmi_render::load_earth_image(&path, max_width);
            if let Ok(image) = &result {
                log::info!("Earth map {}x{} ready in {:.2?}", image.width, image.height, started.elapsed());
            }
            let _ = tx.send(result);
            ctx.request_repaint();
        })
        .expect("failed to spawn texture thread");
    rx
}
