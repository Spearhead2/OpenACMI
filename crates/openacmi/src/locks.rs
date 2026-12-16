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
const MOST_DASHES: usize = 400;
/// Metres in front of the camera where a line that passes it is cut off.
const NEAREST: f64 = 0.5;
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
    // Everything is laid out on the screen and then put back in the world,
    // so that dashes keep their size however the line lies to the camera:
    // across the view, or running away from it almost end-on.
    let camera = view.camera;
    let (right, up, forward) = (camera.right(), camera.up(), camera.forward());
    // Right, up and depth, as the camera sees a place.
    let seen = |place: DVec3| {
        let from_eye = place - camera.eye;
        DVec3::new(from_eye.dot(right), from_eye.dot(up), from_eye.dot(forward))
    };
    let placed = |seen: DVec3| camera.eye + right * seen.x + up * seen.y + forward * seen.z;
    // Points on screen for each unit of slope away from the middle of the view.
    let height = view.viewport_height.max(1.0) as f64;
    let focal = height / (2.0 * (camera.fov_y as f64 * 0.5).tan());

    // The part of the line in front of the camera.
    let (mut a, mut b) = (seen(start), seen(end));
    if a.z < NEAREST && b.z < NEAREST {
        return;
    }
    if a.z < NEAREST {
        a = a.lerp(b, (NEAREST - a.z) / (b.z - a.z));
    } else if b.z < NEAREST {
        b = b.lerp(a, (NEAREST - b.z) / (a.z - b.z));
    }
    let on_screen = |seen: DVec3| glam::DVec2::new(seen.x, seen.y) * (focal / seen.z);
    let (from, to) = (on_screen(a), on_screen(b));
    let length = from.distance(to);
    let Some(along) = (to - from).try_normalize() else { return };
    // To the left of the way the dashes go. It is the other side for a line
    // going the other way, which is what keeps two apart.
    let across = glam::DVec2::new(-along.y, along.x);

    // The stretch that can be in the window, as distances along the line on
    // screen. The window's width is not known here: no window is wider than this.
    let (mut shown_from, mut shown_to) = (0.0_f64, length);
    for (at, step, limit) in [(from.x, along.x, height * 2.5), (from.y, along.y, height * 0.6)] {
        if step.abs() < 1e-9 {
            if at.abs() > limit {
                return;
            }
            continue;
        }
        let (one, other) = ((-limit - at) / step, (limit - at) / step);
        shown_from = shown_from.max(one.min(other));
        shown_to = shown_to.min(one.max(other));
    }
    if shown_to <= shown_from {
        return;
    }

    // The place in the world that is drawn at a distance along the line on
    // screen, and to its side. Equal steps on screen are not equal steps in
    // the world: far parts of the line are squeezed together.
    let place = |distance: f64, aside: f64| {
        let part = distance / length;
        let part = part * a.z / (part * a.z + (1.0 - part) * b.z);
        let centre = a.lerp(b, part);
        let aside = across * (aside * centre.z / focal);
        placed(centre + DVec3::new(aside.x, aside.y, 0.0))
    };
    let lane = if mutual { LANE } else { 0.0 };
    let color = [rgb[0], rgb[1], rgb[2], ALPHA];

    // A dash starts at every whole spacing, moved on by the clock.
    let phase = (view.clock * SPEED).fract();
    let first = ((shown_from - DASH) / SPACING - phase).floor().max(-1.0) as i64;
    for dash in (first..).take(MOST_DASHES) {
        let begins = (dash as f64 + phase) * SPACING;
        if begins >= shown_to {
            break;
        }
        let (begins, ends) = (begins.max(0.0), (begins + DASH).min(length));
        if ends <= begins {
            continue;
        }
        for strand in 0..STRANDS {
            let aside = lane + (strand as f64 / (STRANDS - 1) as f64 - 0.5) * WIDTH;
            out.extend([begins, ends].map(|distance| LineVertex::new(place(distance, aside), color)));
        }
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

    /// The line runs away from the camera almost end-on, from close by to
    /// far off: its dashes must still be the same size on screen.
    #[test]
    fn dashes_keep_their_size_seen_nearly_end_on() {
        let camera = camera();
        let viewport = glam::Vec2::new(1600.0, 900.0);
        let (start, end) = (DVec3::new(-30.0, -20.0, 19_900.0), DVec3::new(900.0, 400.0, 2_000.0));
        let mut lines = Vec::new();
        stream(&mut lines, start, end, false, [255, 0, 0], &view(&camera, 0.3));
        let seen: Vec<glam::Vec2> = lines.iter().map(|vertex| camera.project(world(vertex), viewport).unwrap()).collect();
        let dashes: Vec<&[glam::Vec2]> = seen.chunks(STRANDS * 2).collect();
        assert!(dashes.len() > 5, "{} dashes", dashes.len());
        // The first and last may be cut short by the ends of the line.
        for dash in &dashes[1..dashes.len() - 1] {
            let long = dash[0].distance(dash[1]) as f64;
            let wide = dash[0].distance(dash[STRANDS * 2 - 2]) as f64;
            assert!((long - DASH).abs() < 0.5, "a dash {long} points long");
            assert!((wide - WIDTH).abs() < 0.3, "a dash {wide} points wide");
        }
        // And evenly spaced.
        for pair in dashes[1..dashes.len() - 1].windows(2) {
            let apart = pair[0][0].distance(pair[1][0]) as f64;
            assert!((apart - SPACING).abs() < 0.5, "dashes {apart} points apart");
        }
    }
}
