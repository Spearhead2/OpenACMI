//! The cue for a target lock: a thick, half-transparent dashed line whose
//! dashes flow from the object holding the lock to the one it has locked.
//!
//! When two objects have locked each other the two lines keep to their own
//! side of the straight line between them, as traffic does on a road, so
//! both can be told apart.

use acmi_core::{known, ObjectHandle, Recording};
use acmi_render::{Camera, LineVertex};
use glam::DVec3;

use crate::palette::Palette;
use crate::scene::VisibleObject;

/// Sizes on screen, in points: a dash, a dash with the gap after it, and
/// how thick the line is.
const DASH: f64 = 16.0;
const SPACING: f64 = 28.0;
const WIDTH: f64 = 4.5;
/// The thickness is made of this many hairlines side by side.
const STRANDS: usize = 7;
/// How far a line is moved off centre when another runs the other way.
const LANE: f64 = 4.5;
/// Dashes that pass a point each second.
const SPEED: f64 = 1.6;
/// No line is drawn with more dashes than this, however long it is.
const MOST_DASHES: usize = 240;
/// Of each strand. They overlap a little, which brings the whole to about half.
const ALPHA: u8 = 85;

/// The properties a lock can be recorded in: the first target and the eight
/// more the format allows.
const PROPS: [acmi_core::PropId; 9] = [
    known::LOCKED_TARGET,
    known::LOCKED_TARGET2,
    known::LOCKED_TARGET3,
    known::LOCKED_TARGET4,
    known::LOCKED_TARGET5,
    known::LOCKED_TARGET6,
    known::LOCKED_TARGET7,
    known::LOCKED_TARGET8,
    known::LOCKED_TARGET9,
];

/// Who has locked whom at `time`, among the objects on screen.
pub fn active(recording: &Recording, visible: &[VisibleObject], time: f64) -> Vec<(ObjectHandle, ObjectHandle)> {
    let mut pairs = Vec::new();
    for from in visible {
        let object = recording.object(from.handle);
        for prop in &PROPS {
            let target = u64::from_str_radix(object.text_at(*prop, time).trim(), 16).ok().filter(|id| *id != 0);
            let Some(to) = target.and_then(|id| recording.find(id)) else { continue };
            if to != from.handle && visible.iter().any(|other| other.handle == to) && !pairs.contains(&(from.handle, to)) {
                pairs.push((from.handle, to));
            }
        }
    }
    pairs
}

/// What is needed to draw the streams.
pub struct View<'a> {
    pub camera: &'a Camera,
    /// Height of the 3D view, in points.
    pub viewport_height: f32,
    /// Seconds that keep running whether or not the recording plays.
    pub clock: f64,
}

/// Line segments, as pairs of ends, for every lock in `pairs`.
pub fn lines(pairs: &[(ObjectHandle, ObjectHandle)], recording: &Recording, visible: &[VisibleObject], palette: &Palette, view: &View<'_>) -> Vec<LineVertex> {
    let position = |handle: ObjectHandle| visible.iter().find(|object| object.handle == handle).map(|object| object.position);
    let mut out = Vec::new();
    for (from, to) in pairs {
        let (Some(start), Some(end)) = (position(*from), position(*to)) else { continue };
        let [r, g, b, _] = palette.for_object(recording.object(*from)).display.0;
        let mutual = pairs.contains(&(*to, *from));
        stream(&mut out, start, end, mutual, [r, g, b], view);
    }
    out
}

fn stream(out: &mut Vec<LineVertex>, start: DVec3, end: DVec3, mutual: bool, rgb: [u8; 3], view: &View<'_>) {
    let length = start.distance(end);
    let Some(toward) = (end - start).try_normalize() else { return };
    let eye = view.camera.eye;
    // Metres that one point on screen covers at a place.
    let scale = |place: DVec3| view.camera.meters_per_pixel(place.distance(eye).max(1.0), view.viewport_height).max(0.02);
    // Across the line, as the camera sees it. It points the other way for a
    // stream going the other way, which is what keeps two apart.
    let across = |place: DVec3| toward.cross(place - eye).try_normalize().unwrap_or(DVec3::Y);
    let lane = |place: DVec3| if mutual { across(place) * (LANE * scale(place)) } else { DVec3::ZERO };

    // Metres along the line that one point on screen covers at a place. A
    // line seen nearly end-on moves little on screen, so it takes more.
    let along_scale = |place: DVec3| {
        let sight = (place - eye).try_normalize().unwrap_or(DVec3::Z);
        scale(place) / toward.cross(sight).length().max(0.05)
    };
    let color = [rgb[0], rgb[1], rgb[2], ALPHA];
    // One dash, between two distances along the line.
    let mut dash = |from: f64, to: f64| {
        let (from, to) = (from.max(0.0), to.min(length));
        if to <= from {
            return;
        }
        let ends = [start + toward * from, start + toward * to].map(|place| (place + lane(place), across(place) * scale(place)));
        for strand in 0..STRANDS {
            let aside = (strand as f64 / (STRANDS - 1) as f64 - 0.5) * WIDTH;
            out.extend(ends.map(|(place, side)| LineVertex::new(place + side * aside, color)));
        }
    };

    // Dashes sit a fixed distance apart on screen, so the walk along the
    // line counts in screen points and starts a dash at every whole spacing.
    let phase = (view.clock * SPEED).fract();
    // The one that is partly out of the source already.
    let first_gap = SPACING * along_scale(start);
    dash(0.0, (phase - 1.0 + DASH / SPACING) * first_gap);
    let (mut along, mut walked, mut dashes) = (0.0, 1.0 - phase, 0);
    while along < length && dashes < MOST_DASHES {
        let gap = SPACING * along_scale(start + toward * along);
        let step = (gap * 0.2).max(0.5);
        let gained = step / gap;
        if walked + gained >= 1.0 {
            let at = along + (1.0 - walked) * gap;
            dash(at, at + gap * DASH / SPACING);
            dashes += 1;
            walked -= 1.0;
        }
        walked += gained;
        along += step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(camera: &Camera, clock: f64) -> View<'_> {
        View { camera, viewport_height: 900.0, clock }
    }

    fn world(vertex: &LineVertex) -> DVec3 {
        (glam::Vec3::from(vertex.position.high) + glam::Vec3::from(vertex.position.low)).as_dvec3()
    }

    fn camera() -> Camera {
        Camera { eye: DVec3::new(0.0, 0.0, 20_000.0), ..Camera::default() }
    }

    #[test]
    fn dashes_flow_from_one_end_to_the_other() {
        let camera = camera();
        let (start, end) = (DVec3::new(-5000.0, 0.0, 0.0), DVec3::new(5000.0, 0.0, 0.0));
        let mut first = Vec::new();
        stream(&mut first, start, end, false, [255, 0, 0], &view(&camera, 0.0));
        // Whole dashes, each a bundle of strands, none past either end.
        assert_eq!(first.len() % (STRANDS * 2), 0);
        let dashes = first.len() / (STRANDS * 2);
        assert!((5..MOST_DASHES).contains(&dashes), "{dashes} dashes");
        assert!(first.iter().all(|vertex| (-5000.01..=5000.01).contains(&world(vertex).x)));
        assert!(first.iter().all(|vertex| vertex.color[3] == ALPHA));

        // A moment later every dash is nearer the target.
        let mut later = Vec::new();
        stream(&mut later, start, end, false, [255, 0, 0], &view(&camera, 0.1));
        let head = |lines: &[LineVertex]| world(&lines[0]).x;
        assert!(head(&later) > head(&first), "{} then {}", head(&first), head(&later));
    }

    #[test]
    fn two_lines_between_the_same_objects_keep_apart() {
        let camera = camera();
        let (a, b) = (DVec3::new(-5000.0, 0.0, 0.0), DVec3::new(5000.0, 0.0, 0.0));
        let (mut there, mut back) = (Vec::new(), Vec::new());
        stream(&mut there, a, b, true, [255, 0, 0], &view(&camera, 0.0));
        stream(&mut back, b, a, true, [0, 0, 255], &view(&camera, 0.0));
        // Every strand of one is on the other side from every strand of the other.
        let sides = |lines: &[LineVertex]| lines.iter().map(|vertex| world(vertex).y).fold((f64::MAX, f64::MIN), |(low, high), y| (low.min(y), high.max(y)));
        let (there, back) = (sides(&there), sides(&back));
        assert!(there.0 > back.1 || back.0 > there.1, "{there:?} and {back:?}");
    }
}
