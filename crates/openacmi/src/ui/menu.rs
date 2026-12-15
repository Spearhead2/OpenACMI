//! Main menu bar.

use crate::app::App;

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| file_menu(app, ui));
        ui.menu_button("Real-Time Telemetry", |ui| {
            if ui.button("Connect to Data Stream…").clicked() {
                app.ui.connection_open = true;
                ui.close();
            }
            if ui.add_enabled(app.rtt.is_some(), egui::Button::new("Disconnect")).clicked() {
                app.disconnect();
                ui.close();
            }
        });
        ui.menu_button("View", |ui| {
            super::panels::menu(app, ui);
            ui.separator();
            let panels = &mut app.settings.panels;
            ui.checkbox(&mut panels.track_selection, "Primary / Secondary Track Selection");
            ui.checkbox(&mut panels.render_info, "Render Information");
        });
        ui.menu_button("Data", |ui| {
            if ui.button("Air Defence Database…").on_hover_text("The SAMs, guns and radars threat rings are drawn for, and their ranges").clicked() {
                app.ui.threat_editor.open = true;
                ui.close();
            }
        });
        ui.menu_button("About", |ui| {
            if ui.button("About OpenACMI…").clicked() {
                app.ui.about_open = true;
                ui.close();
            }
            ui.separator();
            super::update_toast::updates(app, ui);
        });
        // Against the far edge: light, dark, or as the system is set.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let chosen = app.settings.general.theme;
            for theme in crate::config::Theme::ALL.into_iter().rev() {
                let hover = match theme {
                    crate::config::Theme::System => "Follow the system's light or dark setting".to_owned(),
                    other => format!("{} theme", other.label()),
                };
                if theme_button(ui, theme, chosen == theme).on_hover_text(hover).clicked() && chosen != theme {
                    app.set_theme(ui.ctx(), theme);
                }
            }
        });
    });
}

fn file_menu(app: &mut App, ui: &mut egui::Ui) {
    let has_data = !app.session.recording.is_empty();
    if ui.add(egui::Button::new("Open…").shortcut_text("Ctrl+O")).clicked() {
        ui.close();
        app.open_file_dialog();
    }
    if ui.add_enabled(has_data, egui::Button::new("Save As…").shortcut_text("Ctrl+S")).clicked() {
        ui.close();
        app.save_file_dialog();
    }
    if ui
        .button("Import Falcon BMS Steerpoints…")
        .on_hover_text("Draws the steerpoints, map lines and preplanned threats of a pilot's callsign.ini in the 3D view")
        .clicked()
    {
        ui.close();
        app.import_mission_dialog();
    }
    let can_export = has_data && app.session.primary.is_some();
    if ui
        .add_enabled(can_export, egui::Button::new("Export Telemetry (CSV)…"))
        .on_disabled_hover_text("Select a primary object first")
        .clicked()
    {
        ui.close();
        app.export_telemetry_dialog();
    }
    if ui.add_enabled(has_data, egui::Button::new("Close")).clicked() {
        ui.close();
        app.disconnect();
        app.session.close();
    }

    ui.separator();
    ui.menu_button("Recent Files", |ui| {
        if app.settings.recent_files.paths.is_empty() {
            ui.weak("No recent files");
        }
        let mut chosen = None;
        for path in &app.settings.recent_files.paths {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let exists = path.is_file();
            let hover = if exists { path.display().to_string() } else { "File not found".to_owned() };
            let button = ui.add_enabled(exists, egui::Button::new(name));
            if button.on_hover_text(&hover).on_disabled_hover_text(&hover).clicked() {
                chosen = Some(path.clone());
            }
        }
        if let Some(path) = chosen {
            ui.close();
            app.load_file(path);
        }
    });

    ui.separator();
    let models = match app.user_models {
        0 => "No models of your own are loaded: aircraft are drawn as generic shapes.".to_owned(),
        count => format!("{count} models from {}", app.user_data.display()),
    };
    if ui.button("Preferences…").clicked() {
        ui.close();
        app.ui.preferences_open = true;
    }
    if ui
        .button("3D Model Folder…")
        .on_hover_text(format!("{models}\nChoose the folder holding your .glb / .obj models, or the data folder containing 'meshes'."))
        .clicked()
    {
        ui.close();
        app.model_folder_dialog();
    }

    ui.separator();
    if ui.button("Quit").clicked() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// A button for one theme, with its picture drawn in the colour the
/// interface's own text has: a sun, a moon, or a screen for the system's choice.
fn theme_button(ui: &mut egui::Ui, theme: crate::config::Theme, selected: bool) -> egui::Response {
    use crate::config::Theme;
    use std::f32::consts::{PI, TAU};

    let (rect, response) = ui.allocate_exact_size(egui::vec2(24.0, 18.0), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let visuals = ui.style().interact_selectable(&response, selected);
    if selected || response.hovered() {
        ui.painter().rect_filled(rect, 3.0, visuals.weak_bg_fill);
    }
    let stroke = egui::Stroke::new(1.4, visuals.text_color());
    let (painter, centre) = (ui.painter(), rect.center());
    let around = |centre: egui::Pos2, radius: f32, angle: f32| centre + radius * egui::vec2(angle.cos(), angle.sin());
    match theme {
        Theme::Light => {
            painter.circle_stroke(centre, 3.0, stroke);
            for ray in 0..8 {
                let angle = ray as f32 / 8.0 * TAU;
                painter.line_segment([around(centre, 4.9, angle), around(centre, 6.6, angle)], stroke);
            }
        }
        Theme::Dark => {
            // A disc with a bite taken out of its upper right.
            let (radius, bite_radius, apart) = (5.6_f32, 4.7_f32, 3.6_f32);
            let toward = -PI / 4.0;
            let bite = around(centre, apart, toward);
            let open = ((radius * radius + apart * apart - bite_radius * bite_radius) / (2.0 * radius * apart)).acos();
            let inner = ((bite_radius * bite_radius + apart * apart - radius * radius) / (2.0 * bite_radius * apart)).acos();
            const STEPS: usize = 20;
            let step = |from: f32, to: f32, at: usize| from + (to - from) * at as f32 / STEPS as f32;
            // Two arcs, drawn apart so that the horns where they meet stay sharp.
            let outer: Vec<egui::Pos2> = (0..=STEPS).map(|at| around(centre, radius, step(toward + open, toward + TAU - open, at))).collect();
            let hollow: Vec<egui::Pos2> = (0..=STEPS).map(|at| around(bite, bite_radius, step(toward + PI + inner, toward + PI - inner, at))).collect();
            painter.add(egui::Shape::line(outer, stroke));
            painter.add(egui::Shape::line(hollow, stroke));
        }
        Theme::System => {
            let screen = egui::Rect::from_center_size(centre - egui::vec2(0.0, 1.5), egui::vec2(13.0, 8.5));
            painter.rect_stroke(screen, 1.5, stroke, egui::StrokeKind::Middle);
            let foot = egui::pos2(centre.x, screen.bottom() + 2.6);
            painter.line_segment([egui::pos2(centre.x, screen.bottom()), foot], stroke);
            painter.line_segment([foot - egui::vec2(3.2, 0.0), foot + egui::vec2(3.2, 0.0)], stroke);
        }
    }
    response
}
