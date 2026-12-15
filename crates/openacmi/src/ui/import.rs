//! The question asked when a file that is not plainly a recording is
//! dropped on the window: what is it?

use std::path::PathBuf;

use acmi_io::falcon::{self, Theater};

use crate::app::App;

/// Larger files are not read to see what they are.
const LARGEST_READ: u64 = 4 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportKind {
    Recording,
    FalconDtc,
}

/// A file waiting for the user to say what it is.
pub struct ImportPrompt {
    pub path: PathBuf,
    pub kind: ImportKind,
    /// The file's text, if it is a Falcon BMS `callsign.ini` with mission
    /// data in it.
    dtc: Option<String>,
    pub theaters: Vec<Theater>,
    pub theater: usize,
    /// The theatres were read from the Falcon BMS folder the file is in.
    installed: bool,
}

impl ImportPrompt {
    /// `near` is the latitude and longitude being looked at, which picks the
    /// theatre offered first.
    pub fn new(path: PathBuf, near: (f64, f64)) -> Self {
        let small = std::fs::metadata(&path).is_ok_and(|meta| meta.len() <= LARGEST_READ);
        let text = small.then(|| std::fs::read(&path).ok()).flatten().map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        let dtc = text.filter(|text| falcon::looks_like_dtc(text));

        let mut theaters = falcon::installed_theaters(&path);
        let installed = !theaters.is_empty();
        if !installed {
            theaters = Theater::built_in();
        }
        let distance =
            |theater: &Theater| acmi_core::geo::great_circle_distance_m(near.0, near.1, theater.center_latitude, theater.center_longitude);
        let theater = (0..theaters.len()).min_by(|a, b| distance(&theaters[*a]).total_cmp(&distance(&theaters[*b]))).unwrap_or(0);

        let kind = if dtc.is_some() { ImportKind::FalconDtc } else { ImportKind::Recording };
        Self { path, kind, dtc, theaters, theater, installed }
    }

    /// Picks a theatre by name, as its own file spells it.
    pub fn with_theater(mut self, name: &str) -> Self {
        if let Some(index) = self.theaters.iter().position(|theater| theater.name.eq_ignore_ascii_case(name)) {
            self.theater = index;
        }
        self
    }

    /// Does what the user chose.
    pub fn load(self, app: &mut App) {
        match (self.kind, &self.dtc, self.theaters.get(self.theater)) {
            (ImportKind::Recording, _, _) => app.load_file(self.path),
            (ImportKind::FalconDtc, Some(text), Some(theater)) => app.load_mission(&self.path, text, theater),
            _ => app.ui.error = Some(format!("{} has no Falcon BMS steerpoints in it.", self.path.display())),
        }
    }
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    let Some(mut prompt) = app.ui.import.take() else { return };
    let (mut load, mut cancel) = (false, false);
    egui::Window::new("What is this file?").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO).show(
        ctx,
        |ui| {
            let name = prompt.path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
            ui.strong(name).on_hover_text(prompt.path.display().to_string());
            ui.add_space(6.0);
            ui.radio_value(&mut prompt.kind, ImportKind::FalconDtc, "Falcon BMS callsign.ini")
                .on_hover_text("A pilot's data cartridge: its steerpoints, map lines and preplanned threats are drawn in the 3D view");
            ui.radio_value(&mut prompt.kind, ImportKind::Recording, "ACMI recording");

            let ready = match prompt.kind {
                ImportKind::Recording => true,
                ImportKind::FalconDtc if prompt.dtc.is_none() => {
                    ui.add_space(6.0);
                    ui.colored_label(egui::Color32::from_rgb(255, 170, 60), "This file has no [STPT] section, so there are no steerpoints to read.");
                    false
                }
                ImportKind::FalconDtc => {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Theatre");
                        let selected = prompt.theaters.get(prompt.theater).map_or("", |theater| theater.name.as_str());
                        egui::ComboBox::from_id_salt("import_theater").selected_text(selected).show_ui(ui, |ui| {
                            for (index, theater) in prompt.theaters.iter().enumerate() {
                                ui.selectable_value(&mut prompt.theater, index, &theater.name);
                            }
                        });
                    })
                    .response
                    .on_hover_text("The file gives places in the theatre's own map coordinates, so the same numbers mean somewhere else in another theatre");
                    if !prompt.installed {
                        ui.weak("Other theatres are offered when the file is dropped from\ninside its Falcon BMS folder (User\\Config).");
                    }
                    true
                }
            };

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                load = ui.add_enabled(ready, egui::Button::new("Load")).clicked();
                cancel = ui.button("Cancel").clicked();
            });
        },
    );
    if load {
        prompt.load(app);
    } else if !cancel {
        app.ui.import = Some(prompt);
    }
}
