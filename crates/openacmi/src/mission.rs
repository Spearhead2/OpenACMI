//! Mission data laid over the 3D view: the steerpoints, map lines and
//! preplanned threats of a pilot's Falcon BMS `callsign.ini`.
//!
//! It is not part of a recording. It stays on screen until it is removed or
//! another file replaces it, whatever recording is opened meanwhile.

use acmi_core::geo;
use acmi_io::falcon::{Dtc, Point, Theater};
use acmi_render::LineVertex;
use glam::DVec3;

const FEET: f64 = 0.3048;
/// How far above the ground everything is drawn, to stay clear of it.
const LIFT_M: f64 = 20.0;
/// Longest stretch of a line drawn straight. Longer ones are bent to follow
/// the ground.
const STEP_M: f64 = 1500.0;
const ROUTE: [u8; 4] = [255, 255, 255, 235];
const LINE: [u8; 4] = [205, 215, 225, 215];
const THREAT: [u8; 4] = [255, 90, 80, 235];

/// What a mark stands for, which decides its symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkKind {
    /// A steerpoint of the flight plan.
    Steerpoint,
    /// A point of its own: a target, or a weapon's target.
    Target,
    /// A preplanned threat.
    Threat,
}

/// A labelled place.
#[derive(Debug, Clone)]
pub struct Mark {
    pub kind: MarkKind,
    pub label: String,
    place: Place,
}

/// Latitude and longitude in degrees, and metres above sea level.
#[derive(Debug, Clone, Copy)]
struct Place {
    latitude: f64,
    longitude: f64,
    alt_m: f64,
}

struct Path {
    places: Vec<Place>,
    color: [u8; 4],
    dashed: bool,
}

pub struct Mission {
    /// Name of the file it came from.
    pub name: String,
    pub theater: String,
    pub visible: bool,
    pub marks: Vec<Mark>,
    paths: Vec<Path>,
    /// Preplanned threats with a range: where, and how far in metres.
    circles: Vec<(Place, f64)>,
    /// What [`Mission::rebuild`] made of it: line segments as pairs of ends,
    /// and where each mark stands.
    pub lines: Vec<LineVertex>,
    pub mark_positions: Vec<DVec3>,
}

impl Mission {
    pub fn from_dtc(dtc: &Dtc, theater: &Theater, name: String) -> Self {
        let place = |point: &Point| {
            let (latitude, longitude) = theater.to_geo(point.north_ft, point.east_ft);
            Place { latitude, longitude, alt_m: point.alt_ft * FEET }
        };
        let titled = |number: String, name: &str| if name.is_empty() { number } else { format!("{number} {name}") };

        let mut marks = Vec::new();
        for point in &dtc.steerpoints {
            let kind = if dtc.route().any(|on_route| on_route.number == point.number) { MarkKind::Steerpoint } else { MarkKind::Target };
            marks.push(Mark { kind, label: titled(point.number.to_string(), &point.name), place: place(&point.at) });
        }
        for point in &dtc.weapon_targets {
            marks.push(Mark { kind: MarkKind::Target, label: titled(format!("W{}", point.number), &point.name), place: place(&point.at) });
        }
        for threat in &dtc.threats {
            let label = if threat.name.is_empty() { threat.number.to_string() } else { threat.name.clone() };
            marks.push(Mark { kind: MarkKind::Threat, label, place: place(&threat.at) });
        }

        let mut paths = vec![Path { places: dtc.route().map(|point| place(&point.at)).collect(), color: ROUTE, dashed: false }];
        paths.extend(dtc.lines.iter().map(|line| Path { places: line.iter().map(place).collect(), color: LINE, dashed: true }));
        let circles = dtc.threats.iter().filter(|threat| threat.range_nm > 0.0).map(|threat| (place(&threat.at), threat.range_nm * geo::METERS_PER_NM));

        Self {
            name,
            theater: theater.name.clone(),
            visible: true,
            circles: circles.collect(),
            marks,
            paths,
            lines: Vec::new(),
            mark_positions: Vec::new(),
        }
    }

    /// The middle of everything marked: `(latitude, longitude)`.
    pub fn centre(&self) -> Option<(f64, f64)> {
        let sum = self.marks.iter().map(|mark| geo::geo_to_world(mark.place.latitude, mark.place.longitude, 0.0)).reduce(|a, b| a + b)?;
        let (latitude, longitude, _) = geo::world_to_geo(sum);
        Some((latitude, longitude))
    }

    /// Works out what to draw. `ground` gives the height of the terrain on
    /// screen at a place, where it is known; the file's own heights stand in
    /// where it is not.
    pub fn rebuild(&mut self, ground: &dyn Fn(f64, f64) -> Option<f64>) {
        let stand = |world: DVec3, alt_m: f64| {
            let (latitude, longitude, _) = geo::world_to_geo(world);
            geo::geo_to_world(latitude, longitude, ground(latitude, longitude).unwrap_or(alt_m) + LIFT_M)
        };
        let world = |place: &Place| geo::geo_to_world(place.latitude, place.longitude, 0.0);

        self.mark_positions = self.marks.iter().map(|mark| stand(world(&mark.place), mark.place.alt_m)).collect();
        self.lines.clear();
        for path in &self.paths {
            for pair in path.places.windows(2) {
                let (from, to) = (world(&pair[0]), world(&pair[1]));
                let steps = ((from.distance(to) / STEP_M).ceil() as usize).clamp(1, 2000);
                let at = |step: usize| {
                    let t = step as f64 / steps as f64;
                    stand(from.lerp(to, t), pair[0].alt_m + (pair[1].alt_m - pair[0].alt_m) * t)
                };
                for step in (0..steps).filter(|step| !path.dashed || step % 2 == 0) {
                    self.lines.extend([LineVertex::new(at(step), path.color), LineVertex::new(at(step + 1), path.color)]);
                }
            }
        }
        for (centre, radius_m) in &self.circles {
            const SIDES: usize = 72;
            let frame = geo::LocalFrame::at(world(centre));
            let rim = |side: usize| {
                let (sin, cos) = (side as f64 / SIDES as f64 * std::f64::consts::TAU).sin_cos();
                stand(world(centre) + (frame.east * sin + frame.north * cos) * *radius_m, centre.alt_m)
            };
            for side in 0..SIDES {
                self.lines.extend([LineVertex::new(rim(side), THREAT), LineVertex::new(rim(side + 1), THREAT)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acmi_io::falcon::parse_dtc;

    const DTC: &str = "[STPT]\n\
        target_0=1402191.5, 1569470.375, -703.4, 1, Not set\n\
        target_1=1402191.5, 1592430.25, -773.7, 0, Not set\n\
        target_14=1034889.0, 1633510.125, -1397.03, -1, Range 700 RNG F-4 Wreck\n\
        ppt_0=1402300.875, 1570452.0, -707.0, 2.0, B6\n\
        lineSTPT_0=1151002.0, 1674805.0, -937.0\nlineSTPT_1=1148827.0, 1586932.125, -2400.4\n";

    fn mission() -> Mission {
        let theater = Theater::built_in().into_iter().find(|theater| theater.name == "ITO").unwrap();
        Mission::from_dtc(&parse_dtc(DTC), &theater, "Pilot.ini".to_owned())
    }

    #[test]
    fn marks_are_labelled_by_what_they_are() {
        let mission = mission();
        let marks: Vec<(MarkKind, &str)> = mission.marks.iter().map(|mark| (mark.kind, mark.label.as_str())).collect();
        assert_eq!(
            marks,
            [
                (MarkKind::Steerpoint, "1"),
                (MarkKind::Steerpoint, "2"),
                (MarkKind::Target, "15 Range 700 RNG F-4 Wreck"),
                (MarkKind::Threat, "B6"),
            ]
        );
        let (latitude, longitude) = mission.centre().unwrap();
        assert!((30.0..32.0).contains(&latitude) && (34.0..36.0).contains(&longitude), "{latitude}, {longitude}");
    }

    #[test]
    fn lines_follow_the_ground_they_are_given() {
        let mut mission = mission();
        mission.rebuild(&|_, _| Some(1000.0));
        assert_eq!(mission.mark_positions.len(), mission.marks.len());
        assert!(mission.lines.len().is_multiple_of(2) && mission.lines.len() > 72 * 2);
        let height = |world: DVec3| geo::world_to_geo(world).2;
        assert!(mission.mark_positions.iter().all(|position| (height(*position) - 1000.0 - LIFT_M).abs() < 0.01));

        // Without terrain, the file's own heights are used.
        mission.rebuild(&|_, _| None);
        assert!((height(mission.mark_positions[0]) - 703.4 * FEET - LIFT_M).abs() < 0.01);
    }
}
