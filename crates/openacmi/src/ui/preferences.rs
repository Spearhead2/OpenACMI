//! The Preferences window: every setting that is not changed often enough
//! to live in the View panel, grouped by what it affects.
//!
//! Changes apply as they are made unless a row says "restart". To add a
//! setting: a field in `config.rs` and a row in the matching section here.

use crate::app::App;
use crate::config::{Rgba, Settings, Units};

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.ui.preferences_open {
        return;
    }
    let mut open = true;
    let mut pick_model_folder = false;
    // `true` to associate, `false` to remove the association.
    let mut associate: Option<bool> = None;
    egui::Window::new("Preferences")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_size([540.0, 620.0])
        .default_pos(ctx.content_rect().center() - egui::vec2(270.0, 320.0))
        .min_size([420.0, 260.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.weak("Changes apply at once and are saved on exit. Hover a setting for what it does.");
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let user_data = app.user_data.display().to_string();
                let user_models = app.user_models;
                let association = app.ui.association.get_or_insert_with(crate::file_association::status).clone();
                let settings = &mut app.settings;
                general(ui, settings, &user_data, user_models, &mut pick_model_folder);
                if let Some(change) = file_association(ui, &association) {
                    associate = Some(change);
                }
                camera(ui, settings);
                hud(ui, settings);
                threats(ui, settings);
                objects(ui, settings);
                scaling(ui, settings);
                trails(ui, settings);
                lighting(ui, settings);
                atmosphere(ui, settings);
                terrain(ui, settings, &mut app.ui.tile_cache);
                imagery(ui, settings);
                grid(ui, settings);
                ui.add_space(8.0);
            });
        });
    app.ui.preferences_open = open;
    if pick_model_folder {
        app.model_folder_dialog();
    }
    if let Some(register) = associate {
        let result = if register { crate::file_association::register() } else { crate::file_association::remove() };
        if let Err(err) = result {
            app.ui.error = Some(format!("Cannot change the .acmi file association: {err}"));
        }
        // Look again rather than assume it worked.
        app.ui.association = None;
    }
}

/// Set by `--preferences`, so a screenshot shows every setting.
pub static EXPAND_ALL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The association of `.acmi` files with this program: where it stands and
/// a button to change it. Returns `Some(true)` to associate, `Some(false)`
/// to remove the association.
fn file_association(ui: &mut egui::Ui, association: &crate::file_association::Association) -> Option<bool> {
    use crate::file_association::Association;
    let mut change = None;
    egui::CollapsingHeader::new(egui::RichText::new("File association").strong()).default_open(true).show(ui, |ui| {
        let about = "Covers .acmi, .zip.acmi and .txt.acmi: Windows goes by the last extension. \
                     Set for your user account only; no administrator rights needed.";
        match association {
            Association::Ours => {
                ui.label("Recordings (.acmi, .zip.acmi, .txt.acmi) open with this program.").on_hover_text(about);
                if ui.button("Stop opening .acmi files with OpenACMI").clicked() {
                    change = Some(false);
                }
            }
            Association::Overridden => {
                ui.label("OpenACMI is registered for .acmi files, but Windows is using a program you chose earlier.").on_hover_text(about);
                ui.weak(
                    "To switch: right-click a recording, Open with › Choose another app, pick OpenACMI and choose Always,\nor set it in Windows' default apps settings.",
                );
                ui.horizontal(|ui| {
                    if ui.button("Open default apps settings").clicked() {
                        crate::file_association::open_default_apps_settings();
                    }
                    if ui.button("Remove the association").clicked() {
                        change = Some(false);
                    }
                });
            }
            Association::OtherCopy(path) => {
                ui.label(format!("Recordings open with another copy of OpenACMI:\n{path}")).on_hover_text(about);
                ui.horizontal(|ui| {
                    if ui.button("Use this copy instead").clicked() {
                        change = Some(true);
                    }
                    if ui.button("Remove the association").clicked() {
                        change = Some(false);
                    }
                });
            }
            Association::NotOurs => {
                ui.label("Recordings do not open with OpenACMI when double-clicked.").on_hover_text(about);
                if ui.button("Open .acmi, .zip.acmi and .txt.acmi files with OpenACMI").on_hover_text(about).clicked() {
                    change = Some(true);
                }
                ui.weak("If you have already chosen another program for .acmi in Windows, Windows keeps that choice;\nOpenACMI will then be listed under \"Open with\" for you to pick.");
            }
            Association::Unsupported => {
                ui.weak("On this system, file associations are set through the desktop environment.");
            }
        }
        ui.add_space(4.0);
    });
    change
}

/// A collapsible group of settings laid out as `name | control` rows, with
/// a button that puts the group back to its defaults.
fn section(ui: &mut egui::Ui, title: &str, open: bool, reset: impl FnOnce(), rows: impl FnOnce(&mut egui::Ui)) {
    let mut reset = Some(reset);
    // The development flag that opens this window also unfolds every section.
    let open = open || EXPAND_ALL.load(std::sync::atomic::Ordering::Relaxed);
    egui::CollapsingHeader::new(egui::RichText::new(title).strong()).default_open(open).show(ui, |ui| {
        egui::Grid::new(title).num_columns(2).spacing([16.0, 6.0]).min_col_width(170.0).show(ui, rows);
        if ui.small_button("Reset to defaults").clicked() {
            if let Some(reset) = reset.take() {
                reset();
            }
        }
        ui.add_space(4.0);
    });
}

/// One row: the setting's name, explained on hover, and its control.
fn row(ui: &mut egui::Ui, name: &str, about: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.label(name).on_hover_text(about);
    ui.horizontal(control);
    ui.end_row();
}

/// A note beside settings that are only read when the program starts.
fn restart(ui: &mut egui::Ui) {
    ui.weak("restart").on_hover_text("Takes effect the next time the program starts");
}

fn color(ui: &mut egui::Ui, color: &mut Rgba) {
    ui.color_edit_button_srgba_unmultiplied(&mut color.0);
}

fn text(ui: &mut egui::Ui, value: &mut String, hint: &str) {
    ui.add(egui::TextEdit::singleline(value).hint_text(hint).desired_width(300.0));
}

fn general(ui: &mut egui::Ui, settings: &mut Settings, user_data: &str, user_models: usize, pick_model_folder: &mut bool) {
    // The model folder is not something to reset by accident.
    let reset = |general: &mut crate::config::General, loading: &mut crate::config::Loading| {
        let folder = std::mem::take(&mut general.user_data_dir);
        *general = crate::config::General { user_data_dir: folder, ..Default::default() };
        *loading = Default::default();
    };
    let (general, loading) = (&mut settings.general, &mut settings.loading);
    let mut do_reset = false;
    section(ui, "General", true, || do_reset = true, |ui| {
        row(ui, "Units", "Units used throughout: feet, knots and nautical miles, or metric", |ui| {
            ui.selectable_value(&mut general.units, Units::Aviation, "ft / kt / nm");
            ui.selectable_value(&mut general.units, Units::Metric, "metric");
        });
        row(ui, "3D model folder", "Folder with your .glb / .obj models (or the data folder containing 'meshes')", |ui| {
            if ui.button("Choose…").clicked() {
                *pick_model_folder = true;
            }
            let found = if user_models == 0 { "no models found".to_owned() } else { format!("{user_models} models") };
            ui.add(egui::Label::new(egui::RichText::new(format!("{found} in {user_data}")).weak()).truncate());
        });
        row(ui, "Background", "Colour of space behind the globe", |ui| color(ui, &mut general.background));
        row(ui, "Anti-aliasing", "4× multisampling of the 3D view: smoother edges for a little GPU time", |ui| {
            ui.checkbox(&mut general.antialiasing, "");
            restart(ui);
        });
        row(
            ui,
            "Keep one frame in",
            "Thins recordings as they load: 1 keeps everything. Raise only for files too large for memory. Applies to the next file opened.",
            |ui| {
                ui.add(egui::DragValue::new(&mut loading.keep_every_nth_frame).range(1..=100));
            },
        );
    });
    if do_reset {
        reset(general, loading);
    }
}

fn camera(ui: &mut egui::Ui, settings: &mut Settings) {
    let camera = &mut settings.camera;
    let mut do_reset = false;
    section(ui, "Camera", false, || do_reset = true, |ui| {
        row(ui, "Field of view", "Vertical field of view of the 3D view", |ui| {
            ui.add(egui::Slider::new(&mut camera.fov_deg, 20.0..=100.0).suffix("°"));
        });
        row(ui, "Mouse orbit speed", "Degrees of orbit per pixel dragged, in tracking and free modes", |ui| {
            ui.add(egui::Slider::new(&mut camera.orbit_sensitivity, 0.05..=1.0).suffix(" °/px"));
        });
        row(ui, "Keyboard orbit speed", "Degrees per second when orbiting with the arrow keys", |ui| {
            ui.add(egui::Slider::new(&mut camera.key_orbit_speed, 10.0..=180.0).suffix(" °/s"));
        });
        row(ui, "Tracking distance", "How far from an object the tracking camera starts", |ui| {
            ui.add(egui::Slider::new(&mut camera.tracking_distance_m, 15.0..=5000.0).logarithmic(true).suffix(" m"));
        });
        row(ui, "Free camera speed", "Starting speed of the free camera; the mouse wheel changes it in flight", |ui| {
            ui.add(egui::Slider::new(&mut camera.free_speed_mps, 10.0..=100_000.0).logarithmic(true).suffix(" m/s"));
        });
    });
    if do_reset {
        *camera = Default::default();
    }
}

fn hud(ui: &mut egui::Ui, settings: &mut Settings) {
    let hud = &mut settings.hud;
    let mut do_reset = false;
    section(ui, "Cockpit HUD", false, || do_reset = true, |ui| {
        row(ui, "Show in cockpit view", "A head-up display over the cockpit view of an aircraft", |ui| {
            ui.checkbox(&mut hud.show, "");
        });
        row(ui, "Colour", "Colour of the symbology", |ui| color(ui, &mut hud.color));
        row(ui, "Size", "Size of the symbology", |ui| {
            ui.add(egui::Slider::new(&mut hud.scale, 0.5..=2.0).suffix("×"));
        });
    });
    if do_reset {
        *hud = Default::default();
    }
}

fn threats(ui: &mut egui::Ui, settings: &mut Settings) {
    use crate::config::{ThreatRanges, ThreatStyle};
    let threats = &mut settings.threats;
    let mut do_reset = false;
    section(ui, "Threat rings", false, || do_reset = true, |ui| {
        row(ui, "Show", "Rings around air-defence sites the recording names. Ranges are approximate: see assets/threats.toml", |ui| {
            ui.checkbox(&mut threats.show, "");
        });
        row(ui, "Ranges", "The engagement range (how far it shoots), the detection range (how far it sees), or both", |ui| {
            for ranges in ThreatRanges::ALL {
                ui.selectable_value(&mut threats.ranges, ranges, ranges.label());
            }
        });
        row(ui, "Drawn as", "The threat ring model scaled to the range, a circle laid on the terrain, or both", |ui| {
            for style in ThreatStyle::ALL {
                ui.selectable_value(&mut threats.style, style, style.label());
            }
        });
        row(ui, "Merge nearby sites", "Where sites of one side stand together, draw one detection ring for them all, at the furthest range among them", |ui| {
            ui.checkbox(&mut threats.merge_detection, "");
        });
        row(ui, "Opacity", "How solid the rings are", |ui| {
            ui.add(egui::Slider::new(&mut threats.opacity, 0.1..=1.0));
        });
        row(ui, "Selected objects only", "Draw rings only for the sites of the primary and secondary objects", |ui| {
            ui.checkbox(&mut threats.selected_only, "");
        });
    });
    if do_reset {
        *threats = Default::default();
    }
}

fn objects(ui: &mut egui::Ui, settings: &mut Settings) {
    let objects = &mut settings.objects;
    let mut do_reset = false;
    section(ui, "Objects and labels", false, || do_reset = true, |ui| {
        row(ui, "Labels", "Name tags next to objects in the 3D view", |ui| {
            ui.checkbox(&mut objects.show_labels, "");
        });
        row(ui, "Most labels shown", "Labels are drawn for at most this many objects, nearest first", |ui| {
            ui.add(egui::DragValue::new(&mut objects.max_labels).range(0..=5000).speed(5));
        });
        row(ui, "Primary–secondary line", "Colour of the line joining the two selected objects", |ui| {
            color(ui, &mut objects.relation_line_color);
        });
    });
    if do_reset {
        // Which kinds of object are shown belongs to the View panel.
        // Sizes belong to the Object size section.
        let keep = (objects.min_pixel_radius, objects.scaling.clone());
        *objects = crate::config::Objects { visible_categories: objects.visible_categories, ..Default::default() };
        (objects.min_pixel_radius, objects.scaling) = keep;
    }
}

fn scaling(ui: &mut egui::Ui, settings: &mut Settings) {
    let objects = &mut settings.objects;
    let mut do_reset = false;
    section(ui, "Object size", false, || do_reset = true, |ui| {
        let scaling = &mut objects.scaling;
        row(ui, "Enlarge distant objects", "Keep models visible from far away by drawing them larger than life; off draws everything at real size", |ui| {
            ui.checkbox(&mut scaling.enabled, "");
        });
        let enabled = scaling.enabled;
        row(ui, "Smallest size on screen", "Radius an enlarged model keeps on screen", |ui| {
            ui.add_enabled(enabled, egui::Slider::new(&mut objects.min_pixel_radius, 2.0..=40.0).suffix(" px"));
        });
        row(ui, "Largest enlargement", "Models are never drawn more than this many times life size, so from far enough they shrink and vanish", |ui| {
            let mut limited = scaling.max_enlargement > 0.0;
            if ui.add_enabled(enabled, egui::Checkbox::new(&mut limited, "")).changed() {
                scaling.max_enlargement = if limited { 500.0 } else { 0.0 };
            }
            if limited {
                ui.add_enabled(enabled, egui::Slider::new(&mut scaling.max_enlargement, 1.0..=100_000.0).logarithmic(true).suffix("×"));
            } else {
                ui.weak("no limit");
            }
        });
        row(ui, "Real size within", "Closer than this, models are not enlarged; the enlargement eases in up to twice this distance. 0 enlarges at any distance.", |ui| {
            let mut km = scaling.start_distance_m / 1000.0;
            if ui.add_enabled(enabled, egui::Slider::new(&mut km, 0.0..=200.0).suffix(" km").fixed_decimals(1)).changed() {
                scaling.start_distance_m = km * 1000.0;
            }
        });
        row(ui, "Weapons", "Size on screen of enlarged weapons, relative to other objects", |ui| {
            ui.add_enabled(enabled, egui::Slider::new(&mut scaling.weapon_size, 0.1..=2.0).suffix("×"));
        });
        row(ui, "Static objects", "Size on screen of enlarged buildings, navaids and other fixed objects, relative to other objects", |ui| {
            ui.add_enabled(enabled, egui::Slider::new(&mut scaling.static_size, 0.1..=2.0).suffix("×"));
        });
        row(ui, "Model scale", "Size of every model relative to real life, at any distance", |ui| {
            ui.add(egui::Slider::new(&mut scaling.model_scale, 0.25..=20.0).logarithmic(true).suffix("×"));
        });
    });
    if do_reset {
        let defaults = crate::config::Objects::default();
        objects.min_pixel_radius = defaults.min_pixel_radius;
        objects.scaling = defaults.scaling;
    }
}

fn trails(ui: &mut egui::Ui, settings: &mut Settings) {
    let trails = &mut settings.trails;
    let mut do_reset = false;
    section(ui, "Trails", false, || do_reset = true, |ui| {
        row(ui, "Most points per trail", "Longer trails are thinned to about this many points", |ui| {
            ui.add(egui::DragValue::new(&mut trails.max_points).range(16..=20_000).speed(8));
        });
        row(ui, "Altitude line spacing", "Seconds of flight between the vertical lines dropped to the ground", |ui| {
            ui.add(egui::Slider::new(&mut trails.altitude_line_spacing_s, 0.25..=10.0).logarithmic(true).suffix(" s"));
        });
        row(ui, "Ribbon trails", "Aircraft leave a band in the plane of their wings, which shows rolls", |ui| {
            ui.checkbox(&mut trails.ribbons, "");
        });
        row(ui, "Ribbon width", "1 is about a wingspan", |ui| {
            ui.add(egui::Slider::new(&mut trails.ribbon_width, 0.25..=4.0).logarithmic(true).suffix("×"));
        });
        row(ui, "Ribbon opacity", "How solid ribbons are at their most visible", |ui| {
            ui.add(egui::Slider::new(&mut trails.ribbon_opacity, 0.05..=1.0));
        });
    });
    if do_reset {
        // Whether and how long trails are drawn belongs to the View panel.
        let keep = (trails.show, trails.past_seconds, trails.future_seconds, trails.show_altitude_lines);
        *trails = Default::default();
        (trails.show, trails.past_seconds, trails.future_seconds, trails.show_altitude_lines) = keep;
    }
}

fn lighting(ui: &mut egui::Ui, settings: &mut Settings) {
    let lighting = &mut settings.lighting;
    let mut do_reset = false;
    section(ui, "Sun and lighting", false, || do_reset = true, |ui| {
        row(ui, "Sun lighting", "Light the globe and objects from the sun; off shows everything fully lit", |ui| {
            ui.checkbox(&mut lighting.enabled, "");
        });
        row(ui, "Night-side brightness", "Light that reaches surfaces facing away from the sun", |ui| {
            ui.add(egui::Slider::new(&mut lighting.ambient, 0.0..=1.0));
        });
        row(ui, "Sun at recorded time", "Place the sun where it really was at the recording's date and time", |ui| {
            ui.checkbox(&mut lighting.follow_recording_time, "");
        });
        row(ui, "Fixed sun longitude", "Where the sun is overhead when not following the recording (or it has no date)", |ui| {
            ui.add(egui::Slider::new(&mut lighting.sun_longitude_deg, -180.0..=180.0).suffix("°"));
        });
        row(ui, "Fixed sun latitude", "Where the sun is overhead when not following the recording (or it has no date)", |ui| {
            ui.add(egui::Slider::new(&mut lighting.sun_latitude_deg, -23.5..=23.5).suffix("°"));
        });
    });
    if do_reset {
        *lighting = Default::default();
    }
}

fn atmosphere(ui: &mut egui::Ui, settings: &mut Settings) {
    let earth = &mut settings.earth;
    let mut do_reset = false;
    section(ui, "Sky and world map", false, || do_reset = true, |ui| {
        row(ui, "Atmosphere", "Sky, haze and the blue rim of the planet", |ui| {
            ui.checkbox(&mut earth.show_atmosphere, "");
        });
        row(ui, "Amount of air", "1 is the real atmosphere; less is clearer, more is hazier", |ui| {
            ui.add(egui::Slider::new(&mut earth.atmosphere_strength, 0.0..=3.0));
        });
        row(ui, "Sky brightness", "Brightness of the sky and haze", |ui| {
            ui.add(egui::Slider::new(&mut earth.atmosphere_exposure, 0.2..=3.0));
        });
        row(ui, "Stars", "The stars seen with the naked eye, placed for the recorded date and time", |ui| {
            ui.checkbox(&mut earth.show_stars, "");
        });
        row(ui, "Star brightness", "Brightness of the stars", |ui| {
            ui.add(egui::Slider::new(&mut earth.star_brightness, 0.2..=3.0));
        });
        row(ui, "World map image", "An equirectangular image to use instead of the bundled world map; empty for the bundled one", |ui| {
            text(ui, &mut earth.texture, "bundled map");
            restart(ui);
        });
        row(ui, "World map width", "The map is scaled down to at most this many pixels across", |ui| {
            egui::ComboBox::from_id_salt("map_width").selected_text(earth.texture_max_width.to_string()).show_ui(ui, |ui| {
                for width in [2048, 4096, 8192, 16384] {
                    ui.selectable_value(&mut earth.texture_max_width, width, width.to_string());
                }
            });
            restart(ui);
        });
    });
    if do_reset {
        *earth = Default::default();
    }
}

fn terrain(ui: &mut egui::Ui, settings: &mut Settings, cache: &mut super::tile_cache::TileCache) {
    let terrain = &mut settings.terrain;
    let mut do_reset = false;
    section(ui, "Terrain", false, || do_reset = true, |ui| {
        row(ui, "Download tiles", "Fetch terrain and imagery over the internet; off uses only what is already cached", |ui| {
            ui.checkbox(&mut terrain.online, "");
        });
        row(ui, "Finest detail level", "Deepest zoom level streamed: 12 is about 30 m per height sample", |ui| {
            ui.add(egui::Slider::new(&mut terrain.max_zoom, 4..=15));
        });
        row(ui, "Sharpness", "Screen pixels a terrain sample may cover before more detail loads: lower is sharper and downloads more", |ui| {
            ui.add(egui::Slider::new(&mut terrain.pixels_per_sample, 0.5..=8.0).logarithmic(true).suffix(" px"));
        });
        row(ui, "Height exaggeration", "Multiplier applied to terrain heights; 1 is true to scale", |ui| {
            ui.add(egui::Slider::new(&mut terrain.vertical_exaggeration, 0.5..=5.0).suffix("×"));
        });
        row(ui, "Simultaneous downloads", "How many tiles are fetched at once", |ui| {
            ui.add(egui::Slider::new(&mut terrain.download_threads, 1..=16));
        });
        row(ui, "Elevation server", "Address of Terrarium-encoded elevation tiles, with {z}, {x} and {y} placeholders", |ui| {
            text(ui, &mut terrain.url_template, "https://…/{z}/{x}/{y}.png");
        });
        row(ui, "Cache folder", "Where downloaded tiles are kept; empty for the usual place. Never emptied automatically.", |ui| {
            text(ui, &mut terrain.cache_dir, "default location");
        });
        row(ui, "Downloaded tiles", "Disk space taken by the terrain and imagery tiles downloaded so far", |ui| cache.ui(ui, terrain));
    });
    if do_reset {
        let imagery = terrain.clone();
        *terrain = crate::config::Terrain {
            // The Ground choice belongs to the View panel, the rest to Imagery.
            enabled: imagery.enabled,
            imagery: imagery.imagery,
            elevation_colors: imagery.elevation_colors,
            imagery_url_template: imagery.imagery_url_template,
            imagery_max_zoom: imagery.imagery_max_zoom,
            imagery_relief: imagery.imagery_relief,
            imagery_brightness: imagery.imagery_brightness,
            imagery_saturation: imagery.imagery_saturation,
            imagery_gamma: imagery.imagery_gamma,
            imagery_attribution: imagery.imagery_attribution,
            ..Default::default()
        };
    }
}

fn imagery(ui: &mut egui::Ui, settings: &mut Settings) {
    let terrain = &mut settings.terrain;
    let mut do_reset = false;
    section(ui, "Satellite imagery", false, || do_reset = true, |ui| {
        row(ui, "Brightness", "1 is as served", |ui| {
            ui.add(egui::Slider::new(&mut terrain.imagery_brightness, 0.3..=2.0));
        });
        row(ui, "Saturation", "Colour strength; 1 is as served, 0 is grey", |ui| {
            ui.add(egui::Slider::new(&mut terrain.imagery_saturation, 0.0..=2.0));
        });
        row(ui, "Contrast curve", "Below 1 lifts dark areas such as forest; 1 is as served", |ui| {
            ui.add(egui::Slider::new(&mut terrain.imagery_gamma, 0.4..=1.6));
        });
        row(ui, "Relief shading", "How strongly hill shading is laid over the imagery", |ui| {
            ui.add(egui::Slider::new(&mut terrain.imagery_relief, 0.0..=1.0));
        });
        row(ui, "Imagery server", "Address of Web-Mercator JPEG or PNG tiles, with {z}, {x} and {y} placeholders. Mind the server's terms of use.", |ui| {
            text(ui, &mut terrain.imagery_url_template, "https://…/{z}/{y}/{x}.jpg");
        });
        row(ui, "Server's finest level", "Deepest zoom level the imagery server has; closer views enlarge it", |ui| {
            ui.add(egui::Slider::new(&mut terrain.imagery_max_zoom, 4..=20));
        });
        row(ui, "Credit line", "Shown in the corner of the 3D view while imagery is on", |ui| {
            text(ui, &mut terrain.imagery_attribution, "");
        });
    });
    if do_reset {
        let defaults = crate::config::Terrain::default();
        terrain.imagery_url_template = defaults.imagery_url_template;
        terrain.imagery_max_zoom = defaults.imagery_max_zoom;
        terrain.imagery_relief = defaults.imagery_relief;
        terrain.imagery_brightness = defaults.imagery_brightness;
        terrain.imagery_saturation = defaults.imagery_saturation;
        terrain.imagery_gamma = defaults.imagery_gamma;
        terrain.imagery_attribution = defaults.imagery_attribution;
    }
}

fn grid(ui: &mut egui::Ui, settings: &mut Settings) {
    let (grid, borders) = (&mut settings.grid, &mut settings.borders);
    let mut do_reset = false;
    section(ui, "Grid and borders", false, || do_reset = true, |ui| {
        row(ui, "Grid spacing", "Degrees between lines of latitude and of longitude", |ui| {
            ui.add(egui::DragValue::new(&mut grid.lat_step_deg).range(1.0..=45.0).suffix("° lat"));
            ui.add(egui::DragValue::new(&mut grid.lon_step_deg).range(1.0..=45.0).suffix("° lon"));
            restart(ui);
        });
        row(ui, "Grid colour", "Colour of the grid, and of the equator", |ui| {
            color(ui, &mut grid.color);
            color(ui, &mut grid.equator_color);
            restart(ui);
        });
        row(ui, "Fine grid spacing", "A finer grid that appears when the camera is low", |ui| {
            ui.add(egui::DragValue::new(&mut grid.fine_step_deg).range(0.1..=10.0).speed(0.1).suffix("°"));
            color(ui, &mut grid.fine_color);
            restart(ui);
        });
        row(ui, "Fine grid below", "Camera altitude under which the fine grid is shown", |ui| {
            let mut km = grid.fine_below_altitude_m / 1000.0;
            if ui.add(egui::Slider::new(&mut km, 10.0..=10_000.0).logarithmic(true).suffix(" km")).changed() {
                grid.fine_below_altitude_m = km * 1000.0;
            }
        });
        row(ui, "Border colour", "Colour of country borders", |ui| {
            color(ui, &mut borders.color);
            restart(ui);
        });
    });
    if do_reset {
        // Whether they are shown belongs to the View panel.
        *grid = crate::config::Grid { show: grid.show, ..Default::default() };
        *borders = crate::config::Borders { show: borders.show, ..Default::default() };
    }
}
