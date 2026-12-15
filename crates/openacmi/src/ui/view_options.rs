//! Contents of the "View" panel: camera mode, what is visible and how trails
//! are drawn. Where it is shown is up to [`super::panels`].

use acmi_core::Category;

use crate::app::App;
use crate::camera_controller::CameraMode;
use crate::config::{Ground, Units};

pub(super) fn contents(app: &mut App, ui: &mut egui::Ui) {
    ui.strong("Camera");
    let mut mode = app.controller.mode();
    egui::ComboBox::from_id_salt("camera_mode").selected_text(mode.label()).width(170.0).show_ui(ui, |ui| {
        for candidate in CameraMode::ALL {
            ui.selectable_value(&mut mode, candidate, candidate.label());
        }
    });
    if mode != app.controller.mode() {
        app.set_camera_mode(mode);
    }
    ui.add(egui::Slider::new(&mut app.settings.camera.fov_deg, 20.0..=100.0).text("FOV").suffix("°"));
    ui.checkbox(&mut app.settings.hud.show, "HUD in cockpit view")
        .on_hover_text("A head-up display over the cockpit view of an aircraft: pitch ladder, flight path marker, heading, speed and altitude");

    ui.separator();
    ui.strong("Ground");
    let mut ground = app.settings.terrain.ground();
    egui::ComboBox::from_id_salt("ground")
        .selected_text(ground.label())
        .width(170.0)
        .show_ui(ui, |ui| {
            for candidate in Ground::all() {
                ui.selectable_value(&mut ground, candidate, candidate.label());
            }
        })
        .response
        .on_hover_text("Satellite imagery and elevation are streamed from the internet and cached on disk");
    if ground != app.settings.terrain.ground() {
        app.settings.terrain.set_ground(ground);
    }

    ui.separator();
    ui.strong("Show");
    let settings = &mut app.settings;
    for category in Category::ALL {
        ui.checkbox(&mut settings.objects.visible_categories[category.index()], category.label());
    }
    ui.add_space(4.0);
    ui.checkbox(&mut settings.objects.show_labels, "Labels");
    ui.checkbox(&mut settings.objects.show_locks, "Target locks")
        .on_hover_text("A dashed line that flows from an object to the target it has locked, in the colour of the one holding the lock");
    ui.checkbox(&mut settings.grid.show, "Latitude / longitude grid");
    ui.checkbox(&mut settings.borders.show, "Country borders");
    ui.checkbox(&mut settings.earth.show_atmosphere, "Atmosphere");
    ui.checkbox(&mut settings.earth.show_stars, "Stars").on_hover_text("The stars seen with the naked eye, placed for the recorded date and time");
    threat_rings(ui, &mut settings.threats, &app.threat_sites);
    mission(ui, &mut app.mission);
    ui.checkbox(&mut settings.lighting.enabled, "Sun lighting");
    ui.add_enabled(
        settings.lighting.enabled,
        egui::Checkbox::new(&mut settings.lighting.follow_recording_time, "Sun at recorded time"),
    );

    ui.separator();
    ui.strong("Trails");
    let trails = &mut settings.trails;
    ui.checkbox(&mut trails.show, "Show trails");
    ui.add_enabled_ui(trails.show, |ui| {
        ui.add(
            egui::Slider::new(&mut trails.past_seconds, 0.0..=600.0)
                .text("Past")
                .suffix(" s")
                .logarithmic(true)
                .smallest_positive(1.0),
        );
        ui.add(
            egui::Slider::new(&mut trails.future_seconds, 0.0..=600.0)
                .text("Future")
                .suffix(" s")
                .logarithmic(true)
                .smallest_positive(1.0),
        );
        ui.checkbox(&mut trails.show_altitude_lines, "Altitude lines");
        ui.add_enabled(
            trails.show_altitude_lines,
            egui::Slider::new(&mut trails.altitude_line_spacing_s, 0.25..=10.0).text("Spacing").suffix(" s").logarithmic(true),
        )
        .on_hover_text("Seconds of flight between altitude lines");
        ui.checkbox(&mut trails.ribbons, "Ribbon trails for aircraft")
            .on_hover_text("A band in the plane of the wings, dark on top and light underneath, that shows rolls");
        ui.add_enabled_ui(trails.ribbons, |ui| {
            ui.add(egui::Slider::new(&mut trails.ribbon_width, 0.25..=4.0).text("Width").suffix("×").logarithmic(true))
                .on_hover_text("Ribbon width; 1 is about a wingspan");
            let mut percent = trails.ribbon_opacity * 100.0;
            if ui.add(egui::Slider::new(&mut percent, 5.0..=100.0).text("Opacity").suffix(" %").fixed_decimals(0)).changed() {
                trails.ribbon_opacity = percent / 100.0;
            }
        });
    });

    ui.separator();
    ui.horizontal(|ui| {
        ui.strong("Units");
        ui.selectable_value(&mut settings.general.units, Units::Aviation, "ft / kt / nm");
        ui.selectable_value(&mut settings.general.units, Units::Metric, "metric");
    });
}

/// Steerpoints and lines from a pilot's file, while one is loaded.
fn mission(ui: &mut egui::Ui, mission: &mut Option<crate::mission::Mission>) {
    let Some(loaded) = mission else { return };
    let mut remove = false;
    ui.horizontal(|ui| {
        ui.checkbox(&mut loaded.visible, "Steerpoints & lines").on_hover_text(format!("From {} ({})", loaded.name, loaded.theater));
        remove = ui.small_button("Remove").on_hover_text("Forget this file's steerpoints and lines").clicked();
    });
    if remove {
        *mission = None;
    }
}

/// Threat rings: on or off, which ranges, drawn how, and for which sides.
fn threat_rings(ui: &mut egui::Ui, threats: &mut crate::config::Threats, sites: &[crate::threats::Site]) {
    use crate::config::{ThreatRanges, ThreatStyle};
    ui.checkbox(&mut threats.show, "Threat rings")
        .on_hover_text("How far each air-defence site can shoot and see, from a list of systems with approximate ranges");
    if !threats.show {
        return;
    }
    ui.indent("threat_rings", |ui| {
        egui::ComboBox::from_id_salt("threat_ranges").selected_text(threats.ranges.label()).width(175.0).show_ui(ui, |ui| {
            for ranges in ThreatRanges::ALL {
                ui.selectable_value(&mut threats.ranges, ranges, ranges.label());
            }
        });
        egui::ComboBox::from_id_salt("threat_style").selected_text(threats.style.label()).width(175.0).show_ui(ui, |ui| {
            for style in ThreatStyle::ALL {
                ui.selectable_value(&mut threats.style, style, style.label());
            }
        });
        ui.checkbox(&mut threats.merge_detection, "Merge nearby sites")
            .on_hover_text("Where sites of one side stand together, draw one detection ring for them all, at the furthest range among them");
        ui.checkbox(&mut threats.timeline, "In Threat Envelope (Timeline)").on_hover_text(
            "Mark on the timeline when the primary object is within detection range (amber) and engagement range (red) of another side's air defences",
        );
        // One switch per side that has a site, or had one switched off.
        let mut sides: Vec<String> = sites.iter().map(|site| site.coalition.clone()).chain(threats.hidden_coalitions.iter().cloned()).collect();
        sides.retain(|side| !side.is_empty());
        sides.sort_by_key(|side| side.to_lowercase());
        sides.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        for side in sides {
            let mut shown = !threats.hidden_coalitions.iter().any(|hidden| hidden.eq_ignore_ascii_case(&side));
            if ui.checkbox(&mut shown, &side).changed() {
                threats.hidden_coalitions.retain(|hidden| !hidden.eq_ignore_ascii_case(&side));
                if !shown {
                    threats.hidden_coalitions.push(side);
                }
            }
        }
    });
}
