//! Bottom bar: transport controls and the time slider.

use acmi_core::time::{format_duration, format_utc};
use acmi_core::EventKind;

use crate::app::App;
use crate::timeline::SPEEDS;

const LIVE_COLOR: egui::Color32 = egui::Color32::from_rgb(51, 255, 102);
const PAUSED_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 140, 26);

/// When the object within reach of air defences is: the radar's, the weapons'.
const DETECTED_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 190, 70);
const ENGAGED_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 70, 70);
/// How solid their bands in the track are.
const DETECTED_OPACITY: f32 = 0.45;
const ENGAGED_OPACITY: f32 = 0.6;

/// Height of the whole time bar, its head included, and how far the head
/// sticks out above and below the track, and to each side of its line.
const BAR_HEIGHT: f32 = 30.0;
const HEAD_OVERHANG: f32 = 4.0;
const HEAD_HALF_WIDTH: f32 = 5.0;

/// The part of the recording an object is in the world for, if that is not
/// all of it.
fn life(recording: &acmi_core::Recording, handle: Option<acmi_core::ObjectHandle>) -> Option<(f64, f64)> {
    /// Nearer than this to an end of the recording is that end.
    const SLACK_S: f64 = 0.5;
    let object = recording.get(handle?)?;
    let (start, end) = recording.time_range()?;
    let first = object.track.first_time()?.max(start);
    let last = object.removed_at().unwrap_or(end).clamp(first, end);
    (first > start + SLACK_S || last < end - SLACK_S).then_some((first, last))
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let is_live = app.session.is_live();
    let exposure = app.exposure().clone();
    let lives = [
        life(&app.session.recording, app.session.primary),
        life(&app.session.recording, app.session.secondary).filter(|_| app.session.secondary != app.session.primary),
    ];
    // Separate borrows: the clock is edited while the recording is read.
    let (timeline, recording) = (&mut app.session.timeline, &app.session.recording);
    let range = recording.time_range();
    let (start, end) = range.unwrap_or((0.0, 0.0));

    ui.add_space(5.0);
    ui.horizontal(|ui| {
        ui.add_enabled_ui(range.is_some(), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if transport_button(ui, Icon::ToStart, false).on_hover_text("Go to start").clicked() {
                timeline.seek(start, range);
            }
            if transport_button(ui, Icon::Slower, false).on_hover_text("Slower").clicked() {
                timeline.step_speed(-1);
            }
            let play_icon = if timeline.playing { Icon::Pause } else { Icon::Play };
            if transport_button(ui, play_icon, true).on_hover_text("Play / pause (Space)").clicked() {
                timeline.toggle_play(range);
            }
            if transport_button(ui, Icon::Faster, false).on_hover_text("Faster").clicked() {
                timeline.step_speed(1);
            }
            if transport_button(ui, Icon::ToEnd, false).on_hover_text("Go to end").clicked() {
                timeline.seek(end, range);
            }
            ui.spacing_mut().item_spacing.x = 8.0;

            egui::ComboBox::from_id_salt("playback_speed").selected_text(speed_label(timeline.speed)).width(52.0).show_ui(
                ui,
                |ui| {
                    for speed in SPEEDS {
                        ui.selectable_value(&mut timeline.speed, speed, speed_label(speed));
                    }
                },
            );

            // Elapsed / total, with the wall-clock time when the recording has a date.
            let clock = format!("{} / {}", format_duration(timeline.time - start), format_duration(end - start));
            let utc = recording.absolute_time(timeline.time).map(format_utc);
            let response = ui.monospace(clock);
            if let Some(utc) = &utc {
                response.on_hover_text(format!("{utc} UTC"));
            }

            if is_live {
                let (text, color) = if timeline.follow_live { ("● LIVE", LIVE_COLOR) } else { ("⏸ PAUSED", PAUSED_COLOR) };
                let button = egui::Button::new(egui::RichText::new(text).color(color).strong());
                if ui.add(button).on_hover_text("Follow the live stream").clicked() {
                    timeline.follow_live = !timeline.follow_live;
                    timeline.playing = false;
                }
            }

            // The track takes whatever width is left.
            let size = egui::vec2((ui.available_width() - 6.0).max(80.0), BAR_HEIGHT);
            let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
            let track = Track { rect: rect.shrink2(egui::vec2(HEAD_HALF_WIDTH, HEAD_OVERHANG)), start, end: end.max(start + 1e-6) };
            if let Some(pointer) = response.interact_pointer_pos().filter(|_| response.clicked() || response.dragged()) {
                timeline.seek(track.time_at(pointer.x), range);
            }
            if ui.is_rect_visible(rect) {
                track.paint(ui, &exposure, lives, recording.events(), timeline.time, response.hovered() || response.dragged());
            }
            let hover = response.hover_pos().map(|pointer| pointer.x);
            if let Some(text) = hover.and_then(|x| track.mark_at(x, &exposure, lives)) {
                response.on_hover_text(text);
            }
        });
    });
    ui.add_space(4.0);
}

/// What a transport button shows.
#[derive(Clone, Copy, PartialEq)]
enum Icon {
    ToStart,
    Slower,
    Play,
    Pause,
    Faster,
    ToEnd,
}

/// A round transport button with its icon drawn as shapes, so it is crisp at
/// any scale and does not depend on which glyphs the UI font happens to have.
/// The `primary` one (play / pause) is larger and filled with the accent colour.
fn transport_button(ui: &mut egui::Ui, icon: Icon, primary: bool) -> egui::Response {
    let diameter = if primary { 30.0 } else { 26.0 };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(diameter, 30.0), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let visuals = ui.visuals();
    let enabled = ui.is_enabled();
    let (hovered, pressed) = (response.hovered(), response.is_pointer_button_down_on());
    let accent = visuals.selection.bg_fill;
    let (fill, ink) = match (primary, enabled) {
        (_, false) => (egui::Color32::TRANSPARENT, visuals.widgets.noninteractive.fg_stroke.color.gamma_multiply(0.4)),
        (true, true) => {
            let fill = if pressed { accent.gamma_multiply(0.8) } else if hovered { brighten(accent, 1.2) } else { accent };
            (fill, egui::Color32::WHITE)
        }
        (false, true) => {
            let fill = if pressed {
                visuals.widgets.active.weak_bg_fill
            } else if hovered {
                visuals.widgets.hovered.weak_bg_fill
            } else {
                egui::Color32::TRANSPARENT
            };
            (fill, if hovered { visuals.strong_text_color() } else { visuals.text_color() })
        }
    };
    let painter = ui.painter();
    let center = rect.center();
    painter.circle_filled(center, diameter * 0.5 - 1.0, fill);

    // Icons are laid out in a square of side 2 around the origin.
    let unit = if primary { 5.5 } else { 5.0 };
    let at = |x: f32, y: f32| center + egui::vec2(x, y) * unit;
    let triangle = |tip: f32, base: f32| {
        painter.add(egui::Shape::convex_polygon(vec![at(base, -1.0), at(tip, 0.0), at(base, 1.0)], ink, egui::Stroke::NONE));
    };
    let bar = |left: f32, right: f32| {
        painter.rect_filled(egui::Rect::from_two_pos(at(left, -1.0), at(right, 1.0)), 1.0, ink);
    };
    match icon {
        // Nudged right: a triangle's visual centre is left of its box's.
        Icon::Play => triangle(1.05, -0.65),
        Icon::Pause => {
            bar(-0.8, -0.2);
            bar(0.2, 0.8);
        }
        Icon::Faster => {
            triangle(0.0, -1.1);
            triangle(1.1, 0.0);
        }
        Icon::Slower => {
            triangle(0.0, 1.1);
            triangle(-1.1, 0.0);
        }
        Icon::ToEnd => {
            triangle(0.55, -0.95);
            bar(0.6, 0.95);
        }
        Icon::ToStart => {
            triangle(-0.55, 0.95);
            bar(-0.95, -0.6);
        }
    }
    response
}

fn brighten(color: egui::Color32, factor: f32) -> egui::Color32 {
    let channel = |value: u8| (value as f32 * factor).min(255.0) as u8;
    egui::Color32::from_rgb(channel(color.r()), channel(color.g()), channel(color.b()))
}

fn speed_label(speed: f64) -> String {
    if speed < 1.0 {
        format!("×{speed}")
    } else {
        format!("×{speed:.0}")
    }
}

/// The track of the time bar: where it is on screen and the time it spans.
struct Track {
    rect: egui::Rect,
    start: f64,
    end: f64,
}

impl Track {
    fn x_of(&self, time: f64) -> f32 {
        let fraction = ((time - self.start) / (self.end - self.start)).clamp(0.0, 1.0) as f32;
        egui::lerp(self.rect.left()..=self.rect.right(), fraction)
    }

    fn time_at(&self, x: f32) -> f64 {
        let fraction = ((x - self.rect.left()) / self.rect.width().max(1.0)).clamp(0.0, 1.0) as f64;
        self.start + fraction * (self.end - self.start)
    }

    /// The part of the track between two times, from `top` to `bottom` as
    /// parts of its height.
    fn stretch(&self, (from, to): (f64, f64), top: f32, bottom: f32) -> egui::Rect {
        let (left, right) = (self.x_of(from), self.x_of(to));
        let y = |part: f32| egui::lerp(self.rect.top()..=self.rect.bottom(), part);
        // At least a pixel and a half wide, so that a short visit shows.
        egui::Rect::from_min_max(egui::pos2(left, y(top)), egui::pos2(right.max(left + 1.5), y(bottom)))
    }

    /// Draws the track, what is marked in it, and the head at `time`.
    fn paint(&self, ui: &egui::Ui, exposure: &crate::threats::Exposure, lives: [Option<(f64, f64)>; 2], events: &[acmi_core::Event], time: f64, active: bool) {
        let visuals = ui.visuals();
        let painter = ui.painter();
        let rect = self.rect;
        let ink = visuals.strong_text_color();
        painter.rect_filled(rect, 3.0, visuals.extreme_bg_color);

        // The time the primary object is in the world is lit; the secondary
        // object's is framed.
        if let Some(life) = lives[0] {
            painter.rect_filled(self.stretch(life, 0.0, 1.0), 2.0, ink.gamma_multiply(0.22));
        }
        if let Some(life) = lives[1] {
            let frame = egui::Stroke::new(1.0, ink.gamma_multiply(0.4));
            painter.rect_stroke(self.stretch(life, 0.0, 1.0), 2.0, frame, egui::StrokeKind::Inside);
        }

        // Time within reach of air defences: the radars' along the bottom,
        // the weapons' over it and taller.
        for &stretch in &exposure.detected {
            painter.rect_filled(self.stretch(stretch, 0.72, 1.0), 0.0, DETECTED_COLOR.gamma_multiply(DETECTED_OPACITY));
        }
        for &stretch in &exposure.engaged {
            painter.rect_filled(self.stretch(stretch, 0.45, 1.0), 0.0, ENGAGED_COLOR.gamma_multiply(ENGAGED_OPACITY));
        }

        // Notable events, as ticks hanging from the top.
        const MAX_MARKS: usize = 2000;
        if events.len() <= MAX_MARKS {
            for event in events {
                let color = match event.kind {
                    EventKind::Destroyed => egui::Color32::from_rgb(255, 90, 90),
                    EventKind::Bookmark => egui::Color32::from_rgb(255, 210, 60),
                    EventKind::TakenOff | EventKind::Landed => egui::Color32::from_rgb(120, 190, 255),
                    _ => continue,
                };
                let x = self.x_of(event.time);
                painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.top() + rect.height() * 0.35)], (1.5, color));
            }
        }
        painter.rect_stroke(rect, 3.0, visuals.widgets.noninteractive.bg_stroke, egui::StrokeKind::Inside);

        // The head: a hairline at the exact time, with a pointer above it.
        let x = (self.x_of(time) * ui.pixels_per_point()).round() / ui.pixels_per_point();
        let color = if active { ink } else { visuals.text_color() };
        let (top, bottom) = (rect.top() - HEAD_OVERHANG, rect.bottom() + HEAD_OVERHANG);
        painter.line_segment([egui::pos2(x, top), egui::pos2(x, bottom)], egui::Stroke::new(3.0, visuals.extreme_bg_color.gamma_multiply(0.8)));
        painter.line_segment([egui::pos2(x, top), egui::pos2(x, bottom)], egui::Stroke::new(1.0, color));
        let pointer = vec![egui::pos2(x - HEAD_HALF_WIDTH, top), egui::pos2(x + HEAD_HALF_WIDTH, top), egui::pos2(x, top + HEAD_HALF_WIDTH * 1.4)];
        painter.add(egui::Shape::convex_polygon(pointer, color, egui::Stroke::NONE));
    }

    /// What the marks under the pointer mean, if it is over any.
    fn mark_at(&self, x: f32, exposure: &crate::threats::Exposure, lives: [Option<(f64, f64)>; 2]) -> Option<String> {
        let clock = |time: f64| format_duration(time - self.start);
        let within = |(from, to): (f64, f64)| x >= self.x_of(from) - 1.0 && x <= self.x_of(to) + 1.0;
        let stretch = |what: &str, (from, to): (f64, f64)| format!("{what} from {} to {}", clock(from), clock(to));
        let mut lines = vec![clock(self.time_at(x))];
        for (life, who) in lives.into_iter().zip(["Primary", "Secondary"]) {
            match life {
                Some(life) if within(life) => lines.push(stretch(&format!("{who} object in the world"), life)),
                Some(life) => lines.push(stretch(&format!("{who} object not in the world: it is"), life)),
                None => {}
            }
        }
        if let Some(found) = exposure.engaged.iter().copied().find(|&found| within(found)) {
            lines.push(stretch("Primary object within engagement range of an air defence", found));
        } else if let Some(found) = exposure.detected.iter().copied().find(|&found| within(found)) {
            lines.push(stretch("Primary object within detection range of an air defence", found));
        }
        Some(lines.join("\n"))
    }
}
