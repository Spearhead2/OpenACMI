//! Data › Air Defence Database: the list of SAMs, guns and radars whose
//! ranges the threat rings are drawn at, with a form to change an entry or
//! add one.
//!
//! Changes take effect as they are made and are saved to the user's own
//! `threats.toml` beside the settings file. The list shipped with the
//! program is never written to: a changed entry is stored as the user's
//! version of it and can be put back.

use eframe::egui;

use crate::app::App;
use crate::threats::{Origin, System};

/// State of the database window.
#[derive(Default)]
pub struct ThreatEditor {
    pub open: bool,
    filter: String,
    /// The entry being edited: the name it is stored under, the values in
    /// the form, and its names to match as one line of text.
    draft: Option<Draft>,
}

struct Draft {
    stored_as: String,
    system: System,
    names: String,
}

impl Draft {
    fn of(system: &System) -> Self {
        Self { stored_as: system.name.clone(), system: system.clone(), names: system.names.join(", ") }
    }
}

pub fn show(app: &mut App, ctx: &egui::Context) {
    if !app.ui.threat_editor.open {
        return;
    }
    // Taken out while it is drawn, so that it can change the database.
    let mut editor = std::mem::take(&mut app.ui.threat_editor);
    let mut open = true;
    let mut changed = false;
    egui::Window::new("Air Defence Database")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_size([760.0, 520.0])
        .default_pos(ctx.content_rect().center() - egui::vec2(380.0, 270.0))
        .min_size([560.0, 300.0])
        .show(ctx, |ui| {
            ui.weak("SAMs, guns and radars, and the ranges their threat rings are drawn at. Figures are approximate. Changes apply at once.");
            ui.separator();
            egui::Panel::left("threat_list").resizable(true).default_size(270.0).show(ui, |ui| list(app, &mut editor, ui));
            egui::CentralPanel::default().show(ui, |ui| changed = form(app, &mut editor, ui));
        });
    editor.open = open;
    app.ui.threat_editor = editor;
    if changed {
        app.save_threats();
    }
}

/// The entries, filtered, and the button for a new one.
fn list(app: &mut App, editor: &mut ThreatEditor, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut editor.filter).hint_text("Search").desired_width(150.0));
        if ui.button("New").on_hover_text("Add a system of your own").clicked() {
            // A name that is not taken yet.
            let taken = |name: &str| app.threats.entries().iter().any(|(system, _)| system.name.eq_ignore_ascii_case(name));
            let name = (1..).map(|n| if n == 1 { "New system".to_owned() } else { format!("New system {n}") }).find(|name| !taken(name)).unwrap();
            let system = System { name: name.clone(), names: vec![name], engagement_km: Some(10.0), ..System::default() };
            app.threats.set(&system.name, system.clone());
            editor.draft = Some(Draft::of(&system));
            editor.filter.clear();
            app.save_threats();
        }
    });
    ui.add_space(4.0);
    let filter = editor.filter.to_lowercase();
    let mut chosen = None;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for (system, origin) in app.threats.entries() {
            let found = filter.is_empty() || system.name.to_lowercase().contains(&filter) || system.names.iter().any(|name| name.to_lowercase().contains(&filter));
            if !found {
                continue;
            }
            let selected = editor.draft.as_ref().is_some_and(|draft| draft.stored_as.eq_ignore_ascii_case(&system.name));
            let label = match origin {
                Origin::Bundled => egui::RichText::new(&system.name),
                Origin::Changed => egui::RichText::new(format!("{} (changed)", system.name)).color(ui.visuals().warn_fg_color),
                Origin::Own => egui::RichText::new(format!("{} (yours)", system.name)).color(ui.visuals().hyperlink_color),
            };
            if ui.selectable_label(selected, label).clicked() {
                chosen = Some(Draft::of(system));
            }
        }
    });
    if chosen.is_some() {
        editor.draft = chosen;
    }
}

/// The form for the chosen entry. Returns whether the database changed.
fn form(app: &mut App, editor: &mut ThreatEditor, ui: &mut egui::Ui) -> bool {
    let Some(draft) = editor.draft.as_mut() else {
        ui.weak("Choose a system on the left, or add one with New.");
        return false;
    };
    let origin = app.threats.entries().into_iter().find(|(system, _)| system.name.eq_ignore_ascii_case(&draft.stored_as)).map(|(_, origin)| origin);
    let Some(origin) = origin else {
        editor.draft = None;
        return false;
    };

    let mut edited = false;
    egui::Grid::new("threat_form").num_columns(2).spacing([14.0, 8.0]).show(ui, |ui| {
        ui.label("Name");
        // A shipped entry keeps its name: that is what the change is stored under.
        let name = ui.add_enabled(origin == Origin::Own, egui::TextEdit::singleline(&mut draft.system.name).desired_width(330.0));
        edited |= name.on_disabled_hover_text("The name of a system that came with OpenACMI cannot be changed").changed();
        ui.end_row();

        ui.label("Names to match").on_hover_text("What to look for in an object's name, separated by commas. Case, spaces and hyphens do not matter.");
        edited |= ui.add(egui::TextEdit::singleline(&mut draft.names).hint_text("SA-6, 2K12, Kub").desired_width(330.0)).changed();
        ui.end_row();

        edited |= range(ui, "Engagement range", "How far its weapons reach. Off for a radar on its own.", &mut draft.system.engagement_km, " km", 10.0);
        edited |= range(ui, "Detection range", "How far its radar sees. Off for a system without one.", &mut draft.system.detection_km, " km", 50.0);
        edited |= range(ui, "Minimum range", "Dead zone around the launcher", &mut draft.system.min_engagement_km, " km", 1.0);
        edited |= range(ui, "Ceiling", "Highest target it can reach", &mut draft.system.max_altitude_m, " m", 5000.0);
    });

    ui.add_space(8.0);
    let mut changed = false;
    if edited {
        draft.system.names = draft.names.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect();
        // Only something that can be drawn replaces what is stored.
        let taken = !draft.system.name.eq_ignore_ascii_case(&draft.stored_as)
            && app.threats.entries().iter().any(|(system, _)| system.name.eq_ignore_ascii_case(&draft.system.name));
        if draft.system.is_usable() && !taken {
            app.threats.set(&draft.stored_as, draft.system.clone());
            draft.stored_as = draft.system.name.clone();
            changed = true;
        }
    }
    if !draft.system.is_usable() {
        ui.colored_label(ui.visuals().warn_fg_color, "Needs a name and an engagement or detection range; not saved yet.");
    } else if !draft.system.name.eq_ignore_ascii_case(&draft.stored_as) {
        ui.colored_label(ui.visuals().warn_fg_color, "Another system has that name; not saved yet.");
    } else if draft.system.names.is_empty() {
        ui.colored_label(ui.visuals().warn_fg_color, "Without a name to match, no object will get this system's rings.");
    }

    ui.horizontal(|ui| match origin {
        Origin::Bundled => {
            ui.weak("Came with OpenACMI. A change is kept as your version of it.");
        }
        Origin::Changed => {
            if ui.button("Reset to original").on_hover_text("Discard your changes to this system").clicked() {
                app.threats.remove_own(&draft.stored_as);
                changed = true;
            }
            ui.weak("Your version of a system that came with OpenACMI.");
        }
        Origin::Own => {
            if ui.button("Delete").on_hover_text("Remove this system of yours").clicked() {
                app.threats.remove_own(&draft.stored_as);
                changed = true;
            }
            ui.weak("One of your own.");
        }
    });
    // After a reset the form shows the original; after a delete, nothing.
    if changed && !edited {
        let stored = app.threats.entries().into_iter().find(|(system, _)| system.name.eq_ignore_ascii_case(&draft.stored_as)).map(|(system, _)| Draft::of(system));
        editor.draft = stored;
    }
    if let Some(path) = app.threats_path() {
        ui.add_space(6.0);
        ui.weak(format!("Your systems are saved in {}", path.display()));
    }
    changed
}

/// One optional number: a switch and the value. Returns whether it changed.
fn range(ui: &mut egui::Ui, label: &str, about: &str, value: &mut Option<f64>, unit: &str, initial: f64) -> bool {
    let mut changed = false;
    ui.label(label).on_hover_text(about);
    ui.horizontal(|ui| {
        let mut known = value.is_some();
        if ui.checkbox(&mut known, "").changed() {
            *value = known.then_some(initial);
            changed = true;
        }
        match value {
            Some(number) => {
                let speed = if *number >= 1000.0 { 100.0 } else { 0.5 };
                changed |= ui.add(egui::DragValue::new(number).speed(speed).range(0.0..=100_000.0).suffix(unit)).changed();
            }
            None => {
                ui.weak("none");
            }
        }
    });
    ui.end_row();
    changed
}
