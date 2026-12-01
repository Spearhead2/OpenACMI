//! Threat rings: how far each air-defence site in a recording can see and
//! shoot, drawn around it.
//!
//! A ring can be drawn two ways, or both at once. As a wall: standing on the
//! terrain at the range, fading out towards its top and its bottom, with the
//! shape of the bundled `Core.ThreatRing` model (a band that leans inwards
//! as it rises), scaled evenly so that its rim is at the range. As a circle: a
//! line with a soft band inside it, laid over the terrain.
//!
//! Ranges come from a database of systems (`assets/threats.toml`, which
//! documents the format and its caveats), matched to objects by name the
//! way 3D models are. A recording that states an object's engagement range
//! itself (`EngagementRange`, as Tacview's exporters can) is believed over
//! the database.
//!
//! A site is usually several objects: launchers, radars, a command post.
//! Objects of one system and one side standing close together are drawn as
//! one site, with one pair of rings around their middle.

use std::path::Path;

use acmi_core::geo::{self, EARTH_RADIUS_M};
use acmi_core::props::known;
use acmi_core::{Category, Object, ObjectHandle, PropKind, Recording, TagSet, Unit};
use acmi_render::{CpuMesh, LineVertex};
use glam::DVec3;
use serde::{Deserialize, Serialize};

use crate::config::{ThreatRanges, ThreatStyle, Threats};
use crate::palette::Palette;

/// Objects of one system this close together are one site.
const SITE_RADIUS_M: f64 = 6_000.0;
/// Sites of one side this close together share a detection ring, when the
/// settings ask for that.
const MERGE_RADIUS_M: f64 = 15_000.0;
/// Segments in the smallest ring, and length a segment of a large one may
/// reach before more are used.
const MIN_SEGMENTS: usize = 96;
const MAX_SEGMENT_M: f64 = 2_500.0;
const MAX_SEGMENTS: usize = 720;
/// Height of a ring above the ground it lies on, so that it does not sink
/// into coarse terrain.
const LIFT_M: f64 = 15.0;
/// Columns around a wall, and rows up it, at most.
const MAX_WALL_COLUMNS: usize = 256;
const MAX_WALL_ROWS: usize = 14;
/// Width of the band inside a circle on the ground, as a part of its
/// radius, and the least it may be in metres.
const BAND_WIDTH: f64 = 0.03;
const MIN_BAND_M: f64 = 120.0;
/// How solid that band is at the circle, where it is most.
const BAND_ALPHA: f32 = 0.45;
/// The rings of the site under the pointer: how far their colour goes
/// towards white, and how much more solid they are.
const HIGHLIGHT_WHITE: f32 = 0.5;
const HIGHLIGHT_SOLID: f32 = 2.2;
/// The circle of such a site is drawn again this far inside and outside, as
/// a part of its radius, to thicken it.
const HIGHLIGHT_SPREAD: f64 = 0.004;
/// How far up a wall, as a part of its height, it has stopped following
/// the ground below it and is level.
const LEVEL_BY: f32 = 0.35;
/// How solid the middle of the wall at the weapons' reach is.
const ENGAGEMENT_ALPHA: f32 = 0.3;
/// The low fence at a detection range: how high it stands as a part of the
/// ring's radius, how many dashes go around, how solid it is at the ground,
/// and how far its colour goes towards white.
const FENCE_HEIGHT: f32 = 0.06;
const FENCE_DASHES: usize = 180;
const FENCE_ROWS: usize = 6;
const FENCE_ALPHA: f32 = 0.45;
const FENCE_WHITE: f32 = 0.5;

/// One air-defence system of the database: a weapon, a radar, or both.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct System {
    pub name: String,
    /// Names to look for in an object's name.
    #[serde(rename = "match")]
    pub names: Vec<String>,
    /// How far its weapons reach; none for a radar on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engagement_km: Option<f64>,
    /// How far its radar sees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detection_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_engagement_km: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_altitude_m: Option<f64>,
}

impl System {
    /// Whether there is anything to draw for it: a name and a range.
    pub fn is_usable(&self) -> bool {
        let positive = |range: Option<f64>| range.is_some_and(|range| range > 0.0);
        !self.name.trim().is_empty() && (positive(self.engagement_km) || positive(self.detection_km))
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    system: Vec<System>,
}

/// Where an entry of the database comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Shipped with the program, unchanged.
    Bundled,
    /// Shipped with the program, with the user's changes.
    Changed,
    /// Added by the user.
    Own,
}

/// The systems whose ranges are known: those shipped with the program, and
/// the user's, which are looked at first and replace shipped ones of the
/// same name.
#[derive(Debug, Default)]
pub struct Database {
    bundled: Vec<System>,
    own: Vec<System>,
    /// The entries in force, the user's first.
    systems: Vec<System>,
    /// `(words of a name to look for, index into systems)`.
    names: Vec<(Vec<String>, usize)>,
    /// Changes whenever the entries do.
    revision: u64,
}

impl Database {
    /// Reads the bundled database and each of the user's files that exists.
    pub fn load(bundled: &Path, user: &[&Path]) -> Self {
        let mut database = Database::default();
        for path in user.iter().copied() {
            if let Ok(text) = std::fs::read_to_string(path) {
                match database.add_own(&text) {
                    Ok(count) => log::info!("threat database: {count} of your systems from {}", path.display()),
                    Err(err) => log::error!("threat database {} is not valid: {err}", path.display()),
                }
            }
        }
        match std::fs::read_to_string(bundled) {
            Ok(text) => match database.add_bundled(&text) {
                Ok(count) => log::info!("threat database: {count} systems from {}", bundled.display()),
                Err(err) => log::error!("threat database {} is not valid: {err}", bundled.display()),
            },
            Err(err) => log::warn!("threat database {} unavailable: {err}", bundled.display()),
        }
        database
    }

    /// Adds the systems of the file shipped with the program.
    pub fn add_bundled(&mut self, text: &str) -> Result<usize, toml::de::Error> {
        let file: File = toml::from_str(text)?;
        let before = self.bundled.len();
        for system in file.system {
            if system.is_usable() && !self.bundled.iter().any(|other| other.name.eq_ignore_ascii_case(&system.name)) {
                self.bundled.push(system);
            }
        }
        self.rebuild();
        Ok(self.bundled.len() - before)
    }

    /// Adds the systems of one of the user's files. Among files, the first
    /// to name a system wins.
    pub fn add_own(&mut self, text: &str) -> Result<usize, toml::de::Error> {
        let file: File = toml::from_str(text)?;
        let before = self.own.len();
        for system in file.system {
            if system.is_usable() && !self.own.iter().any(|other| other.name.eq_ignore_ascii_case(&system.name)) {
                self.own.push(system);
            }
        }
        self.rebuild();
        Ok(self.own.len() - before)
    }

    fn rebuild(&mut self) {
        let overridden = |system: &&System| !self.own.iter().any(|own| own.name.eq_ignore_ascii_case(&system.name));
        self.systems = self.own.iter().chain(self.bundled.iter().filter(overridden)).cloned().collect();
        self.names.clear();
        for (index, system) in self.systems.iter().enumerate() {
            self.names.extend(system.names.iter().map(|name| words(name)).filter(|name| !name.is_empty()).map(|name| (name, index)));
        }
        self.revision += 1;
    }

    /// Changes whenever the entries do.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Every entry in force with where it comes from, by name.
    pub fn entries(&self) -> Vec<(&System, Origin)> {
        let mut entries: Vec<(&System, Origin)> = self
            .systems
            .iter()
            .map(|system| {
                let is_own = self.own.iter().any(|own| own.name.eq_ignore_ascii_case(&system.name));
                let is_bundled = self.bundled.iter().any(|bundled| bundled.name.eq_ignore_ascii_case(&system.name));
                (system, if !is_own { Origin::Bundled } else if is_bundled { Origin::Changed } else { Origin::Own })
            })
            .collect();
        entries.sort_by_key(|(system, _)| system.name.to_lowercase());
        entries
    }

    /// Stores the user's version of the entry called `name` (or a new entry
    /// when there is none of that name). A version equal to the shipped one
    /// is no change at all.
    pub fn set(&mut self, name: &str, system: System) {
        self.own.retain(|own| !own.name.eq_ignore_ascii_case(name) && !own.name.eq_ignore_ascii_case(&system.name));
        if !self.bundled.contains(&system) {
            self.own.push(system);
        }
        self.rebuild();
    }

    /// Removes the user's entry called `name`: deletes one they added, or
    /// puts a changed one back as shipped.
    pub fn remove_own(&mut self, name: &str) {
        self.own.retain(|own| !own.name.eq_ignore_ascii_case(name));
        self.rebuild();
    }

    /// The user's entries as a database file.
    pub fn own_file(&self) -> String {
        let systems = toml::to_string(&File { system: self.own.clone() }).unwrap_or_default();
        format!(
            "# Your air-defence systems for OpenACMI: additions to its list, and your\n\
             # versions of entries in it. Written by Data > Air Defence Database; see\n\
             # assets/threats.toml beside the program for what each field means.\n\n{systems}"
        )
    }

    /// The system an object's name speaks of, if any. Among several the
    /// longest name wins, then the one that comes first in the object's name.
    pub fn find(&self, object_name: &str) -> Option<&System> {
        let name = words(object_name);
        let best = self.names.iter().filter_map(|(wanted, index)| {
            let position = mentions(&name, wanted)?;
            let length: usize = wanted.iter().map(String::len).sum();
            // Earlier entries (the user's) win among equals.
            Some(((length, std::cmp::Reverse(position), std::cmp::Reverse(*index)), *index))
        });
        best.max_by_key(|(rank, _)| *rank).map(|(_, index)| &self.systems[index])
    }

    /// The system stored under `name`, whatever the case.
    pub fn by_name(&self, name: &str) -> Option<&System> {
        self.systems.iter().find(|system| system.name.eq_ignore_ascii_case(name))
    }

    /// The system of `object`, if it is something on the surface of a known
    /// kind. Simulators differ in how they tag air defences (Falcon BMS
    /// calls a launcher a plain ground vehicle), so the name decides; what
    /// flies is left out, as missiles and aircraft share those names.
    ///
    /// A system given to the object by hand (Edit Object) comes first: that
    /// system, or none at all.
    pub fn system_of(&self, object: &Object) -> Option<&System> {
        if !can_be_air_defence(object.tags()) {
            return None;
        }
        match object.text(known::AIR_DEFENCE_SYSTEM) {
            "" => self.find(object.name()),
            chosen if chosen.eq_ignore_ascii_case(NO_SYSTEM) => None,
            // A system that is no longer in the list: back to the name.
            chosen => self.by_name(chosen).or_else(|| self.find(object.name())),
        }
    }
}

/// What an object's `AirDefenceSystem` property says when it is to be no
/// air defence at all, whatever its name.
pub const NO_SYSTEM: &str = "None";

/// Whether something with these type tags can be an air-defence unit: what
/// stands on the ground or floats, and anything tagged as anti-aircraft.
pub fn can_be_air_defence(tags: TagSet) -> bool {
    matches!(Category::from_tags(tags), Category::Ground | Category::Ship | Category::Static) || tags.contains(TagSet::ANTI_AIRCRAFT)
}

/// A name as the words that matter for matching: lower case, split at
/// punctuation and wherever letters meet digits, so that "SA-6", "sa 6" and
/// "SA6" are all `sa 6`, and "S-300PS" is `s 300 ps`.
fn words(name: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut joins = false;
    for c in name.chars() {
        if !c.is_alphanumeric() {
            joins = false;
            continue;
        }
        let same_kind = words.last().and_then(|word| word.chars().last()).is_some_and(|before| before.is_ascii_digit() == c.is_ascii_digit());
        if joins && same_kind {
            words.last_mut().unwrap().extend(c.to_lowercase());
        } else {
            words.push(c.to_lowercase().collect());
        }
        joins = true;
    }
    words
}

/// Where `name` has the words of `wanted` in a row, if it does. Whole words
/// only: `sa 1` is not in `sa 10`, nor `hawk` in `blackhawk` or `hawkeye`,
/// but `s 300` is in `s 300 ps` and `buk` in `sa 11 buk ln`.
fn mentions(name: &[String], wanted: &[String]) -> Option<usize> {
    if wanted.is_empty() {
        return None;
    }
    name.windows(wanted.len()).position(|window| window == wanted)
}

/// An air-defence site at one moment: one or more objects of a system.
#[derive(Debug, Clone, PartialEq)]
pub struct Site {
    /// Name of the system, or of the object when the recording gave the range.
    pub system: String,
    /// Side it belongs to, as the recording names it.
    pub coalition: String,
    pub latitude: f64,
    pub longitude: f64,
    pub engagement_m: Option<f64>,
    pub detection_m: Option<f64>,
    /// Dead zone around the launcher, and the highest target it reaches
    /// above its own ground.
    pub min_engagement_m: Option<f64>,
    pub ceiling_m: Option<f64>,
    /// How high the site stands, above sea level.
    pub altitude_m: f64,
    pub color: [u8; 3],
    /// The objects that make up the site, as indices into the recording.
    pub members: Vec<usize>,
}

/// The side an object is on: its coalition, else its colour.
pub fn coalition_of(object: &Object) -> &str {
    match object.text(known::COALITION) {
        "" => object.text(known::COLOR),
        coalition => coalition,
    }
}

/// What is known of an object's reach, in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Reach {
    /// Name of the system, or of the object when the recording gave the range.
    pub system: String,
    pub engagement_m: Option<f64>,
    pub detection_m: Option<f64>,
    pub min_engagement_m: Option<f64>,
    pub ceiling_m: Option<f64>,
    /// The engagement range is the recording's own, not the database's.
    pub recorded: bool,
}

/// The reach of `object` at `time`. The recording's own engagement range
/// wins over the database.
pub fn reach_of(database: &Database, object: &Object, time: f64) -> Option<Reach> {
    // Told by hand to be no air defence: not even with a recorded range.
    if object.text(known::AIR_DEFENCE_SYSTEM).eq_ignore_ascii_case(NO_SYSTEM) {
        return None;
    }
    let number = |prop| object.number_at(prop, PropKind::Number(Unit::Meters), time).map(f64::from).filter(|value| *value > 0.0);
    let (recorded, recorded_ceiling) = (number(known::ENGAGEMENT_RANGE), number(known::VERTICAL_ENGAGEMENT_RANGE));
    let system = database.system_of(object);
    if system.is_none() && recorded.is_none() {
        return None;
    }
    Some(Reach {
        system: system.map_or_else(|| object.name().to_owned(), |system| system.name.clone()),
        engagement_m: recorded.or(system.and_then(|system| system.engagement_km).map(|km| km * 1000.0)),
        detection_m: system.and_then(|system| system.detection_km).map(|km| km * 1000.0),
        min_engagement_m: system.and_then(|system| system.min_engagement_km).map(|km| km * 1000.0),
        ceiling_m: recorded_ceiling.or(system.and_then(|system| system.max_altitude_m)),
        recorded: recorded.is_some(),
    })
}

/// The sites in the world at `time`, nearby objects of a system merged.
pub fn sites(database: &Database, recording: &Recording, palette: &Palette, time: f64) -> Vec<Site> {
    let active = recording.iter().filter(|(_, object)| object.is_active_at(time));
    sites_of(active.filter_map(|(handle, object)| Some((handle, object, reach_of(database, object, time)?))), palette, time)
}

/// Every object of a recording that is an air defence, with its reach as it
/// was when the object appeared: what [`sites_among`] takes, worked out once
/// for many moments.
pub fn units(database: &Database, recording: &Recording) -> Vec<(ObjectHandle, Reach)> {
    recording.iter().filter_map(|(handle, object)| Some((handle, reach_of(database, object, object.track.first_time()?)?))).collect()
}

/// The sites that `units` make up at `time`.
pub fn sites_among(units: &[(ObjectHandle, Reach)], recording: &Recording, palette: &Palette, time: f64) -> Vec<Site> {
    let active = units.iter().filter_map(|(handle, reach)| Some((*handle, recording.get(*handle)?, reach.clone())));
    sites_of(active.filter(|(_, object, _)| object.is_active_at(time)), palette, time)
}

fn sites_of<'a>(units: impl Iterator<Item = (ObjectHandle, &'a Object, Reach)>, palette: &Palette, time: f64) -> Vec<Site> {
    // Position sums per site, for the middle of its members.
    let mut found: Vec<(Site, f64, f64)> = Vec::new();
    for (handle, object, reach) in units {
        let Reach { system, engagement_m, detection_m, min_engagement_m, ceiling_m, .. } = reach;
        let Some(pose) = object.pose_at(time) else { continue };
        let coalition = coalition_of(object);
        let near = found.iter_mut().find(|(site, ..)| {
            site.system == system
                && site.coalition == coalition
                && geo::great_circle_distance_m(site.latitude, site.longitude, pose.lat, pose.lon) < SITE_RADIUS_M
        });
        match near {
            Some((site, latitude_sum, longitude_sum)) => {
                site.members.push(handle.index());
                *latitude_sum += pose.lat;
                *longitude_sum += pose.lon;
                let count = site.members.len() as f64;
                (site.latitude, site.longitude) = (*latitude_sum / count, *longitude_sum / count);
                // `None` sorts below any range, so the furthest wins.
                site.engagement_m = site.engagement_m.into_iter().chain(engagement_m).reduce(f64::max);
                site.detection_m = site.detection_m.into_iter().chain(detection_m).reduce(f64::max);
                site.ceiling_m = site.ceiling_m.into_iter().chain(ceiling_m).reduce(f64::max);
                site.min_engagement_m = site.min_engagement_m.into_iter().chain(min_engagement_m).reduce(f64::min);
                site.altitude_m += (pose.alt - site.altitude_m) / count;
            }
            None => {
                let [r, g, b, _] = palette.for_object(object).display.0;
                let site = Site {
                    system,
                    coalition: coalition.to_owned(),
                    latitude: pose.lat,
                    longitude: pose.lon,
                    engagement_m,
                    detection_m,
                    min_engagement_m,
                    ceiling_m,
                    altitude_m: pose.alt,
                    color: [r, g, b],
                    members: vec![handle.index()],
                };
                found.push((site, pose.lat, pose.lon));
            }
        }
    }
    found.into_iter().map(|(site, ..)| site).collect()
}

/// How something in the air stands to a site whose reach it is within.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    /// Over the ground, from the middle of the site.
    pub distance_m: f64,
    /// Within the radar's reach.
    pub detected: bool,
    /// Within the weapons' reach: near enough, not too near, not too high.
    pub engaged: bool,
    /// Why it is inside the engagement ring and yet out of the weapons' reach.
    pub spared: Option<&'static str>,
}

/// How a point stands to `site`: `None` when it is out of all its reach.
/// The reach is the rings and the ceiling, as flat as they are drawn: the
/// radar's horizon and the hills in between are not reckoned with.
pub fn standing(site: &Site, latitude: f64, longitude: f64, altitude_m: f64) -> Option<Standing> {
    let distance_m = geo::great_circle_distance_m(site.latitude, site.longitude, latitude, longitude);
    let detected = site.detection_m.is_some_and(|reach| distance_m <= reach);
    let in_ring = site.engagement_m.is_some_and(|reach| distance_m <= reach);
    if !detected && !in_ring {
        return None;
    }
    let spared = if !in_ring {
        None
    } else if site.min_engagement_m.is_some_and(|nearest| distance_m < nearest) {
        Some("inside its minimum range")
    } else if site.ceiling_m.is_some_and(|ceiling| altitude_m - site.altitude_m > ceiling) {
        Some("above its ceiling")
    } else {
        None
    };
    Some(Standing { distance_m, detected, engaged: in_ring && spared.is_none(), spared })
}

/// Whether `site` is a threat to an object of `coalition`: another side's,
/// or of no known side, and not the object's own site.
pub fn threatens(site: &Site, object: usize, coalition: &str) -> bool {
    let same_side = !coalition.is_empty() && site.coalition.eq_ignore_ascii_case(coalition);
    !same_side && !site.members.contains(&object)
}

/// Whether the envelopes of air defences matter to an object: to what flies.
pub fn can_be_threatened(object: &Object) -> bool {
    matches!(object.category(), Category::Aircraft | Category::Weapon)
}

/// When, over its life, an object was within reach of the other sides' air
/// defences: stretches of time, in order.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Exposure {
    /// Within some radar's reach.
    pub detected: Vec<(f64, f64)>,
    /// Within some site's weapons' reach.
    pub engaged: Vec<(f64, f64)>,
}

/// The most moments an object's life is looked at for its [`Exposure`], and
/// the least time between two of them.
const EXPOSURE_SAMPLES: usize = 3000;
const EXPOSURE_STEP_S: f64 = 0.5;

/// The exposure of `subject`, leaving out the sides in `hidden`.
pub fn exposure(database: &Database, recording: &Recording, palette: &Palette, subject: ObjectHandle, hidden: &[String]) -> Exposure {
    let mut exposure = Exposure::default();
    let Some(object) = recording.get(subject).filter(|object| can_be_threatened(object)) else { return exposure };
    let (Some(first), Some(last)) = (object.track.first_time(), object.removed_at().or(object.track.last_time())) else { return exposure };
    let units = units(database, recording);
    if units.is_empty() || last <= first {
        return exposure;
    }
    let coalition = coalition_of(object);
    let samples = (((last - first) / EXPOSURE_STEP_S).ceil() as usize).clamp(1, EXPOSURE_SAMPLES);
    let step = (last - first) / samples as f64;
    for sample in 0..=samples {
        let time = first + sample as f64 * step;
        let Some(pose) = object.pose_at(time) else { continue };
        let (mut detected, mut engaged) = (false, false);
        for site in sites_among(&units, recording, palette, time) {
            let shown = !hidden.iter().any(|side| side.eq_ignore_ascii_case(&site.coalition));
            if !shown || !threatens(&site, subject.index(), coalition) {
                continue;
            }
            if let Some(standing) = standing(&site, pose.lat, pose.lon, pose.alt) {
                detected |= standing.detected;
                engaged |= standing.engaged;
            }
        }
        // Each moment stands for the half step before and after it.
        let stretch = ((time - step / 2.0).max(first), (time + step / 2.0).min(last));
        for (inside, stretches) in [(detected, &mut exposure.detected), (engaged, &mut exposure.engaged)] {
            match stretches.last_mut() {
                _ if !inside => {}
                Some(before) if stretch.0 - before.1 < step / 4.0 => before.1 = stretch.1,
                _ => stretches.push(stretch),
            }
        }
    }
    exposure
}

/// The point `distance_m` from a place along `bearing_deg`, on the sphere.
fn destination(latitude: f64, longitude: f64, bearing_deg: f64, distance_m: f64) -> (f64, f64) {
    let (lat, bearing, arc) = (latitude.to_radians(), bearing_deg.to_radians(), distance_m / EARTH_RADIUS_M);
    let to_lat = (lat.sin() * arc.cos() + lat.cos() * arc.sin() * bearing.cos()).asin();
    let to_lon = longitude.to_radians() + (bearing.sin() * arc.sin() * lat.cos()).atan2(arc.cos() - lat.sin() * to_lat.sin());
    (to_lat.to_degrees(), (to_lon.to_degrees() + 540.0).rem_euclid(360.0) - 180.0)
}

/// A circle of `radius_m` around a place, as world points lying on the
/// ground: `ground` gives the height of the terrain where it is known.
#[cfg(test)]
pub fn ring(latitude: f64, longitude: f64, radius_m: f64, ground: &dyn Fn(f64, f64) -> Option<f64>) -> Vec<DVec3> {
    ring_of(segments(radius_m), latitude, longitude, radius_m, ground)
}

/// How many segments a circle of `radius_m` is drawn with.
fn segments(radius_m: f64) -> usize {
    ((std::f64::consts::TAU * radius_m / MAX_SEGMENT_M).ceil() as usize).clamp(MIN_SEGMENTS, MAX_SEGMENTS)
}

fn ring_of(segments: usize, latitude: f64, longitude: f64, radius_m: f64, ground: &dyn Fn(f64, f64) -> Option<f64>) -> Vec<DVec3> {
    (0..segments)
        .map(|step| {
            let (lat, lon) = destination(latitude, longitude, step as f64 * 360.0 / segments as f64, radius_m);
            // Over the sea, and where no terrain is loaded, the ring lies at sea level.
            geo::geo_to_world(lat, lon, ground(lat, lon).unwrap_or(0.0).max(0.0) + LIFT_M)
        })
        .collect()
}

/// Cross-section of a ring's wall: how far out and how high it is at each
/// row from bottom to top, both as parts of the ring's radius, so that the
/// wall is the model scaled evenly.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    /// `(radius, height)`, bottom first. The widest radius is 1.
    rows: Vec<(f32, f32)>,
    /// The parts of a full turn the wall stands on, as `(from, to)` between
    /// 0 and 1, for a wall of dashes. Empty for a whole ring.
    spans: Vec<(f32, f32)>,
    /// Most solid at the bottom and fading out upwards, where a wall is
    /// otherwise most solid half-way up.
    rising: bool,
}

impl Default for Profile {
    /// A plain upright band.
    fn default() -> Self {
        Self { rows: vec![(1.0, 0.0), (1.0, 0.15), (1.0, 0.3)], spans: Vec::new(), rising: false }
    }
}

impl Profile {
    /// Takes the cross-section of a model that is round about its vertical
    /// (y) axis, such as the bundled threat ring. `None` if it has no height
    /// or no width.
    pub fn from_mesh(mesh: &CpuMesh) -> Option<Self> {
        let (mut top, mut widest) = (0.0f32, 0.0f32);
        for vertex in &mesh.vertices {
            let [x, y, z] = vertex.position;
            (top, widest) = (top.max(y), widest.max(x.hypot(z)));
        }
        if !(top > 0.0 && widest > 0.0) {
            return None;
        }
        // The outermost point at each height, heights a hundredth of the top apart.
        let mut levels = std::collections::BTreeMap::<i32, f32>::new();
        for vertex in &mesh.vertices {
            let [x, y, z] = vertex.position;
            let level = levels.entry((y / top * 100.0).round() as i32).or_default();
            *level = level.max(x.hypot(z) / widest);
        }
        let all: Vec<(f32, f32)> = levels.into_iter().map(|(level, radius)| (radius, level as f32 / 100.0 * top / widest)).collect();
        if all.len() < 2 {
            return None;
        }
        // A few rows are enough for a smooth curve.
        let rows = all.len().min(MAX_WALL_ROWS);
        let rows = (0..rows).map(|row| all[row * (all.len() - 1) / (rows - 1)]).collect();
        Some(Self { rows, spans: Vec::new(), rising: false })
    }

    /// A low upright line of dashes that stands on the ground and fades out
    /// upwards: the mark of a detection range.
    pub fn fence() -> Self {
        let rows = (0..FENCE_ROWS).map(|row| (1.0, FENCE_HEIGHT * row as f32 / (FENCE_ROWS - 1) as f32)).collect();
        let dash = 1.0 / FENCE_DASHES as f32;
        let spans = (0..FENCE_DASHES).map(|step| (step as f32 * dash, (step as f32 + 0.5) * dash)).collect();
        Self { rows, spans, rising: true }
    }

    /// How solid the wall is at a row: nothing at the bottom and the top,
    /// most in between. A rising one is solid at the bottom.
    fn fade(&self, row: usize) -> f32 {
        let (bottom, top) = (self.rows[0].1, self.rows[self.rows.len() - 1].1);
        let along = ((self.rows[row].1 - bottom) / (top - bottom).max(f32::EPSILON)).clamp(0.0, 1.0);
        if self.rising {
            return (1.0 - along).powi(2);
        }
        (std::f32::consts::PI * along).sin()
    }
}

/// What is drawn for the threat rings.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Geometry {
    /// Segments of the circles on the ground.
    pub lines: Vec<LineVertex>,
    /// Triangles of the bands inside those circles, lying on the ground.
    pub bands: Vec<LineVertex>,
    /// Triangles of the walls.
    pub walls: Vec<LineVertex>,
}

/// A circle on the ground: the line at `radius_m` and a band fading inwards.
#[allow(clippy::too_many_arguments)]
fn circle(geometry: &mut Geometry, site: &Site, color: [u8; 3], radius_m: f64, opacity: f32, dashed: bool, lit: bool, ground: &dyn Fn(f64, f64) -> Option<f64>) {
    let [r, g, b] = color;
    let alpha = |part: f32| ((opacity * part * if lit { HIGHLIGHT_SOLID } else { 1.0 }).min(1.0) * 255.0).round() as u8;
    let line = [r, g, b, alpha(if dashed { 0.7 } else { 1.0 })];
    let edge = [r, g, b, alpha(BAND_ALPHA * if dashed { 0.5 } else { 1.0 })];
    let clear = [r, g, b, 0];
    // The same points around on both edges of the band.
    let count = segments(radius_m);
    let width = (radius_m * BAND_WIDTH).max(MIN_BAND_M).min(radius_m * 0.5);
    let outer = ring_of(count, site.latitude, site.longitude, radius_m, ground);
    let inner = ring_of(count, site.latitude, site.longitude, radius_m - width, ground);
    for step in 0..outer.len() {
        let next = (step + 1) % outer.len();
        let vertex = |points: &[DVec3], index: usize, color| LineVertex::new(points[index], color);
        geometry.bands.extend([
            vertex(&outer, step, edge),
            vertex(&outer, next, edge),
            vertex(&inner, next, clear),
            vertex(&outer, step, edge),
            vertex(&inner, next, clear),
            vertex(&inner, step, clear),
        ]);
        // A dashed circle leaves out every other pair of segments.
        if !(dashed && step % 4 >= 2) {
            geometry.lines.extend([vertex(&outer, step, line), vertex(&outer, next, line)]);
        }
    }
    if lit {
        // Lines are a pixel wide: two more beside the first make it stand out.
        for spread in [1.0 - HIGHLIGHT_SPREAD, 1.0 + HIGHLIGHT_SPREAD] {
            let beside = ring_of(count, site.latitude, site.longitude, radius_m * spread, ground);
            for step in (0..beside.len()).filter(|step| !(dashed && step % 4 >= 2)) {
                let next = (step + 1) % beside.len();
                geometry.lines.extend([LineVertex::new(beside[step], line), LineVertex::new(beside[next], line)]);
            }
        }
    }
}

/// The wall of a ring of `radius_m` around a place.
fn wall(
    out: &mut Vec<LineVertex>,
    profile: &Profile,
    (latitude, longitude): (f64, f64),
    radius_m: f64,
    [r, g, b]: [u8; 3],
    alpha: f32,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) {
    let around = std::f64::consts::TAU * radius_m;
    let columns = ((around / MAX_SEGMENT_M).ceil() as usize).clamp(MIN_SEGMENTS, MAX_WALL_COLUMNS);
    // The wall stands on the ground below its rim, which rises and falls
    // around the ring, and levels out above it to the height of the ground
    // at the site, so that its top is even. A low fence follows the ground.
    let level = ground(latitude, longitude).unwrap_or(0.0).max(0.0);
    let (bottom, top) = (profile.rows[0].1, profile.rows[profile.rows.len() - 1].1);
    let levelled = |height: f32| -> f64 {
        if profile.rising {
            return 0.0;
        }
        let along = ((height - bottom) / (top - bottom).max(f32::EPSILON) / LEVEL_BY).clamp(0.0, 1.0) as f64;
        along * along * (3.0 - 2.0 * along)
    };
    // One column of vertices per step around, each row at its own distance and height.
    let column = |turn: f64| -> Vec<LineVertex> {
        let bearing = turn.rem_euclid(1.0) * 360.0;
        let rim = destination(latitude, longitude, bearing, radius_m);
        let base = ground(rim.0, rim.1).unwrap_or(0.0).max(0.0);
        (0..profile.rows.len())
            .map(|row| {
                let (radius, height) = profile.rows[row];
                let (lat, lon) = destination(latitude, longitude, bearing, radius_m * radius as f64);
                let color = [r, g, b, (profile.fade(row) * alpha * 255.0).round() as u8];
                let stands_on = base + (level - base) * levelled(height);
                LineVertex::new(geo::geo_to_world(lat, lon, stands_on + height as f64 * radius_m), color)
            })
            .collect()
    };
    // A whole ring, or one stretch of wall for each dash.
    let whole = [(0.0, 1.0)];
    let spans = if profile.spans.is_empty() { &whole[..] } else { &profile.spans[..] };
    for &(from, to) in spans {
        let (from, to) = (from as f64, to as f64);
        let steps = (((to - from) * columns as f64).round() as usize).max(1);
        let mut left = column(from);
        for step in 1..=steps {
            let right = column(from + (to - from) * step as f64 / steps as f64);
            for row in 0..profile.rows.len() - 1 {
                out.extend([left[row], right[row], right[row + 1], left[row], right[row + 1], left[row + 1]]);
            }
            left = right;
        }
    }
}

/// The rings of `sites`, as the settings ask for them. `selected` are the
/// primary and secondary objects, as indices into the recording, and
/// `highlighted` the object under the pointer, whose site stands out.
pub fn geometry(
    sites: &[Site],
    settings: &Threats,
    selected: &[usize],
    highlighted: Option<usize>,
    profile: &Profile,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) -> Geometry {
    let mut geometry = Geometry::default();
    if !settings.show {
        return geometry;
    }
    let opacity = settings.opacity.clamp(0.05, 1.0);
    let shown = |site: &Site| {
        let hidden = settings.hidden_coalitions.iter().any(|coalition| coalition.eq_ignore_ascii_case(&site.coalition));
        !hidden && (!settings.selected_only || site.members.iter().any(|member| selected.contains(member)))
    };
    let fence = Profile::fence();
    for (index, site) in sites.iter().enumerate() {
        if !shown(site) {
            continue;
        }
        // Among sites standing together, only the one that sees furthest
        // draws its detection ring (the first of them, if several do).
        let outranged = settings.merge_detection
            && sites.iter().enumerate().any(|(other_index, other)| {
                other_index != index
                    && shown(other)
                    && other.coalition == site.coalition
                    && (other.detection_m, std::cmp::Reverse(other_index)) > (site.detection_m, std::cmp::Reverse(index))
                    && geo::great_circle_distance_m(site.latitude, site.longitude, other.latitude, other.longitude) < MERGE_RADIUS_M
            });
        let lit = highlighted.is_some_and(|object| site.members.contains(&object));
        let color = if lit { site.color.map(|channel| channel + ((255 - channel) as f32 * HIGHLIGHT_WHITE) as u8) } else { site.color };
        let mut draw = |radius_m: f64, solid: f32, dashed: bool| {
            // The weapons' reach is the wall of the threat ring model. The
            // radar's is a paler low fence, and its circle is dashed.
            let (profile, solid, color) = if dashed {
                (&fence, solid, color.map(|channel| channel + ((255 - channel) as f32 * FENCE_WHITE) as u8))
            } else {
                (profile, solid, color)
            };
            if settings.style != ThreatStyle::Circle {
                let place = (site.latitude, site.longitude);
                let solid = (solid * opacity * if lit { HIGHLIGHT_SOLID } else { 1.0 }).min(1.0);
                wall(&mut geometry.walls, profile, place, radius_m, color, solid, ground);
            }
            if settings.style != ThreatStyle::Wall {
                circle(&mut geometry, site, color, radius_m, opacity, dashed, lit, ground);
            }
        };
        if let Some(engagement_m) = site.engagement_m.filter(|_| settings.ranges != ThreatRanges::Detection) {
            draw(engagement_m, ENGAGEMENT_ALPHA, false);
        }
        if let Some(detection_m) = site.detection_m.filter(|_| settings.ranges != ThreatRanges::Engagement && !outranged) {
            draw(detection_m, FENCE_ALPHA, true);
        }
    }
    geometry
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
        [[system]]
        name = "SA-6 Gainful (2K12 Kub)"
        match = ["SA-6", "2K12", "Kub"]
        engagement_km = 24
        detection_km = 75
        max_altitude_m = 14000

        [[system]]
        name = "SA-10 Grumble (S-300PS)"
        match = ["SA-10", "S-300"]
        engagement_km = 90
        detection_km = 200

        [[system]]
        name = "SA-11 Gadfly (9K37 Buk)"
        match = ["SA-11", "Buk"]
        engagement_km = 35

        [[system]]
        name = "SA-17 Grizzly (Buk-M2)"
        match = ["SA-17", "Buk-M2"]
        engagement_km = 45

        [[system]]
        name = "MIM-23 Hawk"
        match = ["Hawk"]
        engagement_km = 45

        [[system]]
        name = "SA-1 Guild"
        match = ["SA-1"]
        engagement_km = 30
    "#;

    fn database() -> Database {
        let mut database = Database::default();
        assert_eq!(database.add_bundled(SAMPLE).unwrap(), 6);
        database
    }

    #[test]
    fn names_are_split_into_the_words_that_matter() {
        for name in ["SA-6", "sa 6", "SA6", " Sa - 6 "] {
            assert_eq!(words(name), ["sa", "6"], "{name}");
        }
        assert_eq!(words("S-300PS 5P85C ln"), ["s", "300", "ps", "5", "p", "85", "c", "ln"]);
        assert_eq!(words("Hawk ln"), ["hawk", "ln"]);
        assert_eq!(words("Buk-M2"), ["buk", "m", "2"]);
        assert!(words(" - ").is_empty());
    }

    #[test]
    fn objects_are_matched_to_systems_by_name() {
        let database = database();
        let system = |name: &str| database.find(name).map(|system| system.name.as_str());
        // As simulators name them.
        assert_eq!(system("SA-6"), Some("SA-6 Gainful (2K12 Kub)"));
        assert_eq!(system("SA-6 Kub STR 1S91"), Some("SA-6 Gainful (2K12 Kub)"));
        assert_eq!(system("Kub 2P25 ln"), Some("SA-6 Gainful (2K12 Kub)"));
        assert_eq!(system("S-300PS 5P85C ln"), Some("SA-10 Grumble (S-300PS)"));
        assert_eq!(system("SA-10B"), Some("SA-10 Grumble (S-300PS)"));
        assert_eq!(system("Hawk ln"), Some("MIM-23 Hawk"));
        assert_eq!(system("hawk tr"), Some("MIM-23 Hawk"));
        // The longer name wins.
        assert_eq!(system("SA-11 Buk LN 9A310M1"), Some("SA-11 Gadfly (9K37 Buk)"));
        assert_eq!(system("Buk-M2 9A317"), Some("SA-17 Grizzly (Buk-M2)"));
        // A number is not the start of a longer one, a word not part of another.
        assert_eq!(system("SA-1"), Some("SA-1 Guild"));
        assert_eq!(system("SA-13 Strela"), None);
        assert_eq!(system("SA-60"), None);
        assert_eq!(system("Blackhawk"), None);
        assert_eq!(system("Hawkeye"), None);
        assert_eq!(system("T-72B"), None);
        assert_eq!(system(""), None);
    }

    #[test]
    fn the_users_entries_come_before_the_bundled_ones() {
        let mut database = Database::default();
        // The user's file is read first.
        let own = r#"
            [[system]]
            name = "MIM-23 Hawk"
            match = ["Hawk"]
            engagement_km = 60

            [[system]]
            name = "My SAM"
            match = ["Homebrew"]
            engagement_km = 12
        "#;
        assert_eq!(database.add_own(own).unwrap(), 2);
        // The shipped file has a Hawk too: the user's stands in for it.
        assert_eq!(database.add_bundled(SAMPLE).unwrap(), 6);
        assert_eq!(database.systems.len(), 7);
        assert_eq!(database.find("Hawk ln").unwrap().engagement_km, Some(60.0));
        assert_eq!(database.find("Homebrew launcher").unwrap().name, "My SAM");
        assert_eq!(database.find("SA-6").unwrap().engagement_km, Some(24.0));
        let origin = |name: &str| database.entries().into_iter().find(|(system, _)| system.name == name).unwrap().1;
        assert_eq!((origin("MIM-23 Hawk"), origin("My SAM"), origin("SA-1 Guild")), (Origin::Changed, Origin::Own, Origin::Bundled));
    }

    #[test]
    fn a_bad_file_is_an_error_and_adds_nothing() {
        let mut database = Database::default();
        assert!(database.add_bundled("[[system]]\nname = 3").is_err());
        assert!(database.add_own("this is not toml = = =").is_err());
        // A system without a positive range is left out; an empty file is fine.
        assert_eq!(database.add_bundled("[[system]]\nname = \"X\"\nmatch = [\"X\"]\nengagement_km = 0").unwrap(), 0);
        assert_eq!(database.add_bundled("[[system]]\nname = \"X\"\nmatch = [\"X\"]").unwrap(), 0);
        assert_eq!(database.add_own("").unwrap(), 0);
        assert!(database.systems.is_empty());
        assert_eq!(database.find("SA-6"), None);
    }

    #[test]
    fn the_bundled_database_is_valid() {
        let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/threats.toml")).unwrap();
        let mut database = Database::default();
        let count = database.add_bundled(&text).unwrap();
        assert!(count >= 40, "{count} systems");
        for system in &database.systems {
            assert!(!system.names.is_empty() && system.is_usable(), "{}", system.name);
            if let (Some(engagement), Some(detection)) = (system.engagement_km, system.detection_km) {
                assert!(detection > engagement, "{}", system.name);
            }
            if let (Some(engagement), Some(minimum)) = (system.engagement_km, system.min_engagement_km) {
                assert!(minimum < engagement, "{}", system.name);
            }
        }
        let system = |name: &str| database.find(name).map(|system| system.name.as_str());
        // Names as DCS and Falcon BMS write them.
        assert_eq!(system("SA-2"), Some("SA-2 Guideline (S-75)"));
        assert_eq!(system("S-300PS 40B6M tr"), Some("SA-10 Grumble (S-300PS)"));
        assert_eq!(system("SA-11 Buk LN 9A310M1"), Some("SA-11 Gadfly (9K37 Buk)"));
        assert_eq!(system("Patriot ln"), Some("MIM-104 Patriot"));
        assert_eq!(system("Tor 9A331"), Some("SA-15 Gauntlet (9K330 Tor)"));
        assert_eq!(system("Igla-S manpad"), Some("SA-24 Grinch (Igla-S)"));
        assert_eq!(system("SA-18 Igla manpad"), Some("SA-18 Grouse (Igla)"));
        assert_eq!(system("ZSU-23-4 Shilka"), Some("ZSU-23-4 Shilka"));
        // As Falcon BMS writes them: the designation in brackets belongs to
        // the system named first, and radars stand on their own.
        assert_eq!(system("SA-17 (9K37M2)"), Some("SA-17 Grizzly (Buk-M2)"));
        assert_eq!(system("SA-6 (2K12)"), Some("SA-6 Gainful (2K12 Kub)"));
        assert_eq!(system("SA-16 (9K310)"), Some("SA-16 Gimlet (Igla-1)"));
        assert_eq!(system("Straight Flush"), Some("SA-6 Gainful (2K12 Kub)"));
        assert_eq!(system("KS-19"), Some("KS-19 100 mm"));
        let radar = database.find("Flat Face").unwrap();
        assert_eq!((radar.engagement_km, radar.detection_km.is_some()), (None, true));
        assert_eq!(system("Radar P-12"), Some("P-12 Spoon Rest"));
        assert_eq!(system("Tornado IDS"), None);
        assert_eq!(system("Torpedo"), None);
    }

    #[test]
    fn the_users_changes_are_kept_apart_and_written_out() {
        let mut database = database();
        // Changing a shipped entry stores the user's version of it.
        let mut hawk = database.find("Hawk").unwrap().clone();
        hawk.engagement_km = Some(50.0);
        let before = database.revision();
        database.set("MIM-23 Hawk", hawk.clone());
        assert!(database.revision() > before);
        assert_eq!(database.find("Hawk ln").unwrap().engagement_km, Some(50.0));
        // A new one of the user's own, a radar with no weapons.
        let radar = System { name: "My radar".to_owned(), names: vec!["Dish".to_owned()], detection_km: Some(300.0), ..System::default() };
        database.set("My radar", radar.clone());
        assert_eq!(database.find("Big Dish 2").map(|system| system.name.as_str()), Some("My radar"));
        assert_eq!(database.entries().len(), 7);

        // The file holds just those two, and reads back the same.
        let file = database.own_file();
        let mut reread = Database::default();
        assert_eq!(reread.add_own(&file).unwrap(), 2, "{file}");
        assert_eq!(reread.own, vec![hawk.clone(), radar]);

        // Setting the shipped values again is no change; removing undoes.
        hawk.engagement_km = Some(45.0);
        database.set("MIM-23 Hawk", hawk);
        database.remove_own("My radar");
        assert!(database.own.is_empty());
        assert_eq!(database.find("Big Dish 2"), None);
        assert_eq!(database.find("Hawk ln").unwrap().engagement_km, Some(45.0));
    }

    #[test]
    fn a_ring_is_a_circle_of_its_radius_on_the_ground() {
        // Around a site at 36 N, 115 W, on ground 1,200 m up to the north.
        let ground = |latitude: f64, _: f64| (latitude > 36.0).then_some(1200.0);
        let points = ring(36.0, -115.0, 24_000.0, &ground);
        assert!(points.len() >= MIN_SEGMENTS);
        for point in &points {
            let (latitude, longitude, altitude) = geo::world_to_geo(*point);
            let distance = geo::great_circle_distance_m(36.0, -115.0, latitude, longitude);
            assert!((distance - 24_000.0).abs() < 5.0, "{distance}");
            let expected = if latitude > 36.0 { 1200.0 } else { 0.0 } + LIFT_M;
            assert!((altitude - expected).abs() < 1.0, "{altitude} at {latitude}");
        }
        // A long-range ring is cut finer, within limits.
        assert!(ring(36.0, -115.0, 250_000.0, &|_, _| None).len() > points.len());
        assert!(ring(36.0, -115.0, 5_000_000.0, &|_, _| None).len() <= MAX_SEGMENTS);
    }

    fn site(coalition: &str, member: usize) -> Site {
        Site {
            system: "SA-6".to_owned(),
            coalition: coalition.to_owned(),
            latitude: 36.0,
            longitude: -115.0,
            engagement_m: Some(24_000.0),
            detection_m: Some(75_000.0),
            min_engagement_m: Some(4_000.0),
            ceiling_m: Some(14_000.0),
            altitude_m: 500.0,
            color: [255, 77, 77],
            members: vec![member],
        }
    }

    /// A recording of the lines given, after the two header lines.
    fn recording(lines: &str) -> Recording {
        let mut recording = Recording::new();
        let mut parser = acmi_core::Parser::new();
        for line in "FileType=text/acmi/tacview\nFileVersion=2.2".lines().chain(lines.lines()) {
            parser.feed_line(&mut recording, line.trim()).unwrap();
        }
        recording
    }

    #[test]
    fn a_system_given_by_hand_comes_before_the_name() {
        let database = database();
        let mut recording = recording(
            "#0
             a1,T=-115|36|500,Type=Ground+Vehicle,Name=Truck,Coalition=Enemies
             a2,T=-115|36.5|500,Type=Ground+AntiAircraft,Name=SA-6,Coalition=Enemies
             a3,T=-115|37|9000,Type=Air+FixedWing,Name=F-16C,Coalition=Allies",
        );
        let handle = |id| recording.find(id).unwrap();
        let (truck, sam, jet) = (handle(0xa1), handle(0xa2), handle(0xa3));
        let system = |recording: &Recording, handle| database.system_of(recording.object(handle)).map(|system| system.name.clone());
        assert_eq!((system(&recording, truck), system(&recording, sam).is_some()), (None, true));

        // A plain truck becomes a Hawk, and the SA-6 nothing at all.
        recording.edit_text(truck, known::AIR_DEFENCE_SYSTEM, "mim-23 hawk");
        recording.edit_text(sam, known::AIR_DEFENCE_SYSTEM, NO_SYSTEM);
        assert_eq!(system(&recording, truck).as_deref(), Some("MIM-23 Hawk"));
        assert_eq!(system(&recording, sam), None);
        assert_eq!(reach_of(&database, recording.object(sam), 0.0), None);
        let sites = sites(&database, &recording, &Palette::default(), 0.0);
        assert_eq!(sites.iter().map(|site| site.system.as_str()).collect::<Vec<_>>(), ["MIM-23 Hawk"]);

        // What flies takes no system, and a system that is gone leaves the name to decide.
        recording.edit_text(jet, known::AIR_DEFENCE_SYSTEM, "MIM-23 Hawk");
        recording.edit_text(sam, known::AIR_DEFENCE_SYSTEM, "No such system");
        assert_eq!(system(&recording, jet), None);
        assert!(system(&recording, sam).is_some_and(|name| name.starts_with("SA-6")));
        // Taking the choice away again does the same.
        recording.edit_text(truck, known::AIR_DEFENCE_SYSTEM, "");
        assert_eq!(system(&recording, truck), None);
    }

    #[test]
    fn standing_to_a_site_is_range_dead_zone_and_ceiling() {
        // 24 km and 75 km rings, a 4 km dead zone, and 14 km of ceiling above 500 m.
        let site = site("Enemies", 0);
        let at = |km: f64, altitude: f64| standing(&site, 36.0 + km / 111.195, -115.0, altitude);
        assert_eq!(at(100.0, 5000.0), None);
        let seen = at(50.0, 5000.0).unwrap();
        assert_eq!((seen.detected, seen.engaged, seen.spared), (true, false, None));
        assert!((seen.distance_m - 50_000.0).abs() < 100.0, "{}", seen.distance_m);
        let inside = at(20.0, 5000.0).unwrap();
        assert_eq!((inside.detected, inside.engaged, inside.spared), (true, true, None));
        assert!(at(20.0, 14_400.0).unwrap().engaged);
        let high = at(20.0, 14_600.0).unwrap();
        assert_eq!((high.detected, high.engaged, high.spared), (true, false, Some("above its ceiling")));
        let overhead = at(2.0, 5000.0).unwrap();
        assert_eq!((overhead.engaged, overhead.spared), (false, Some("inside its minimum range")));

        // Its own side's site, and the site it is part of, are no threat.
        assert!(threatens(&site, 7, "Allies") && threatens(&site, 7, ""));
        assert!(!threatens(&site, 7, "enemies") && !threatens(&site, 0, "Allies"));
    }

    #[test]
    fn exposure_is_the_time_spent_within_reach() {
        // A jet flies north over an SA-6 at 250 m/s for 800 s: from 100 km
        // south of it to 100 km north. A friendly SA-6 stands under its start.
        let database = database();
        let south = 36.0 - 100.0 / 111.195;
        let north = 36.0 + 100.0 / 111.195;
        let recording = recording(&format!(
            "#0
             a1,T=-115|36|500,Type=Ground+AntiAircraft,Name=SA-6,Coalition=Enemies
             a2,T=-115|{south}|500,Type=Ground+AntiAircraft,Name=SA-6,Coalition=Allies
             b1,T=-115|{south}|6000,Type=Air+FixedWing,Name=F-16C,Coalition=Allies
             #800
             b1,T=-115|{north}|6000"
        ));
        let jet = recording.find(0xb1).unwrap();
        let exposure_of = |hidden: &[String]| exposure(&database, &recording, &Palette::default(), jet, hidden);
        let exposure = exposure_of(&[]);
        // Detected within 75 km: from 100 s to 700 s. Engaged within 24 km:
        // from 304 s to 496 s.
        let near = |stretches: &[(f64, f64)], wanted: &[(f64, f64)]| {
            stretches.len() == wanted.len() && stretches.iter().zip(wanted).all(|(a, b)| (a.0 - b.0).abs() < 2.0 && (a.1 - b.1).abs() < 2.0)
        };
        assert!(near(&exposure.detected, &[(100.0, 700.0)]), "{:?}", exposure.detected);
        assert!(near(&exposure.engaged, &[(304.0, 496.0)]), "{:?}", exposure.engaged);
        // With that side switched off, nothing; and a site has no exposure.
        assert_eq!(exposure_of(&["enemies".to_owned()]), Exposure::default());
        let sam = recording.find(0xa1).unwrap();
        assert_eq!(super::exposure(&database, &recording, &Palette::default(), sam, &[]), Exposure::default());
    }

    #[test]
    fn rings_follow_the_settings() {
        let flat = |_: f64, _: f64| None;
        let sites = [site("Enemies", 0), site("Allies", 1)];
        let settings = Threats { style: ThreatStyle::Both, ranges: ThreatRanges::Both, merge_detection: false, ..Threats::default() };
        let profile = Profile::default();
        let drawn = |settings: &Threats, selected: &[usize]| geometry(&sites, settings, selected, None, &profile, &flat);
        let all = drawn(&settings, &[]);
        assert!(!all.lines.is_empty() && all.lines.len() % 2 == 0);
        assert!(!all.walls.is_empty() && all.walls.len() % 3 == 0);
        assert_eq!(all.lines[0].color[..3], [255, 77, 77]);

        assert_eq!(drawn(&Threats { show: false, ..settings.clone() }, &[]), Geometry::default());
        // Engagement only, detection only: each a part of both.
        let engagement = drawn(&Threats { ranges: ThreatRanges::Engagement, ..settings.clone() }, &[]);
        let detection = drawn(&Threats { ranges: ThreatRanges::Detection, ..settings.clone() }, &[]);
        assert!(!engagement.walls.is_empty() && !detection.walls.is_empty());
        assert_eq!(engagement.walls.len() + detection.walls.len(), all.walls.len());
        assert_eq!(engagement.lines.len() + detection.lines.len(), all.lines.len());
        assert_eq!(engagement.bands.len() + detection.bands.len(), all.bands.len());
        // The two ways of drawing a ring, apart.
        let walls = drawn(&Threats { style: ThreatStyle::Wall, ..settings.clone() }, &[]);
        assert!(walls.lines.is_empty() && walls.bands.is_empty() && walls.walls.len() == all.walls.len());
        let circles = drawn(&Threats { style: ThreatStyle::Circle, ..settings.clone() }, &[]);
        assert!(circles.walls.is_empty() && circles.lines == all.lines && circles.bands == all.bands);
        assert!(!all.bands.is_empty() && all.bands.len() % 3 == 0);
        // The band is solid at the circle and clear on its inside.
        assert!(all.bands[0].color[3] > 0 && all.bands[2].color[3] == 0);
        // One side hidden: half of everything.
        let one_side = drawn(&Threats { hidden_coalitions: vec!["enemies".to_owned()], ..settings.clone() }, &[]);
        assert_eq!(one_side.walls.len() * 2, all.walls.len());
        // Only the selected object's site.
        let selected = Threats { selected_only: true, ..settings.clone() };
        assert_eq!(drawn(&selected, &[]), Geometry::default());
        assert_eq!(drawn(&selected, &[1]).walls.len() * 2, all.walls.len());
    }

    #[test]
    fn sites_standing_together_can_share_a_detection_ring() {
        let flat = |_: f64, _: f64| None;
        // A SAM, its search radar 3 km away, a gun with no radar, another
        // side's site among them, and the same side's site far away.
        let radar = Site { system: "Radar".to_owned(), latitude: 36.03, engagement_m: None, detection_m: Some(160_000.0), ..site("Enemies", 1) };
        let gun = Site { system: "Gun".to_owned(), latitude: 36.01, engagement_m: Some(2_500.0), detection_m: None, ..site("Enemies", 2) };
        let other_side = Site { latitude: 36.02, ..site("Allies", 3) };
        let far = Site { latitude: 38.0, ..site("Enemies", 4) };
        let sites = [site("Enemies", 0), radar, gun, other_side, far];
        let profile = Profile::default();
        let circles = |merge: bool, ranges| {
            let settings = Threats { style: ThreatStyle::Circle, ranges, merge_detection: merge, ..Threats::default() };
            geometry(&sites, &settings, &[], None, &profile, &flat).bands.len()
        };
        // Together, the radar's ring stands for the SAM beside it: exactly
        // the SAM's own is gone. The other side and the far site keep theirs.
        let sam_alone = {
            let settings = Threats { style: ThreatStyle::Circle, ranges: ThreatRanges::Detection, ..Threats::default() };
            geometry(&sites[..1], &settings, &[], None, &profile, &flat).bands.len()
        };
        assert!(sam_alone > 0);
        assert_eq!(circles(true, ThreatRanges::Detection), circles(false, ThreatRanges::Detection) - sam_alone);
        // Engagement rings are never merged.
        assert_eq!(circles(true, ThreatRanges::Engagement), circles(false, ThreatRanges::Engagement));
    }

    #[test]
    fn the_site_under_the_pointer_stands_out() {
        let flat = |_: f64, _: f64| None;
        let sites = [site("Enemies", 0), site("Allies", 1)];
        let settings = Threats { style: ThreatStyle::Both, ranges: ThreatRanges::Engagement, ..Threats::default() };
        let profile = Profile::default();
        let plain = geometry(&sites, &settings, &[], None, &profile, &flat);
        let lit = geometry(&sites, &settings, &[], Some(1), &profile, &flat);
        // The first site is untouched; the second is whiter, more solid, and
        // its circle is drawn three times over.
        let (half_walls, half_lines) = (plain.walls.len() / 2, plain.lines.len() / 2);
        assert_eq!(lit.walls[..half_walls], plain.walls[..half_walls]);
        assert_eq!(lit.lines[..half_lines], plain.lines[..half_lines]);
        assert_eq!(lit.lines.len(), half_lines + 3 * half_lines);
        // Compared where the wall is most solid: its edges are clear either way.
        let solid = |walls: &[LineVertex]| walls[half_walls..].iter().map(|vertex| vertex.color).max_by_key(|color| color[3]).unwrap();
        let (before, after) = (solid(&plain.walls), solid(&lit.walls));
        assert!(after[0] >= before[0] && after[1] > before[1] && after[2] > before[2] && after[3] > before[3], "{before:?} {after:?}");
        // An object that belongs to no site changes nothing.
        assert_eq!(geometry(&sites, &settings, &[], Some(7), &profile, &flat), plain);
    }

    #[test]
    fn a_wall_follows_the_ground_at_its_foot_and_is_level_at_its_top() {
        // Hills: the ground is 3 km higher east of the site than west of it.
        let hills = |_: f64, longitude: f64| Some(if longitude > -115.0 { 3000.0 } else { 0.0 });
        let altitude = |vertex: &LineVertex| {
            let world = DVec3::from_array(vertex.position.high.map(f64::from)) + DVec3::from_array(vertex.position.low.map(f64::from));
            geo::world_to_geo(world).2
        };
        let spread = |profile: &Profile, row: usize| {
            let mut wall_of = Vec::new();
            wall(&mut wall_of, profile, (36.0, -115.0), 24_000.0, [10, 20, 30], 0.5, &hills);
            // The first vertex of each quad is the left column's, at its lower row.
            let rows = profile.rows.len() - 1;
            let at: Vec<f64> = wall_of.chunks_exact(6).skip(row.min(rows - 1)).step_by(rows).map(|quad| altitude(&quad[if row == rows { 5 } else { 0 }])).collect();
            at.iter().copied().fold(f64::MIN, f64::max) - at.iter().copied().fold(f64::MAX, f64::min)
        };
        let ring = Profile { rows: vec![(1.0, 0.0), (1.0, 0.2), (0.9, 0.7), (0.7, 1.0)], spans: Vec::new(), rising: false };
        assert!((spread(&ring, 0) - 3000.0).abs() < 1.0, "{}", spread(&ring, 0));
        assert!(spread(&ring, 2) < 1.0 && spread(&ring, 3) < 1.0, "{} {}", spread(&ring, 2), spread(&ring, 3));
        // The fence keeps to the ground all the way up.
        let fence = Profile::fence();
        assert!((spread(&fence, FENCE_ROWS - 1) - 3000.0).abs() < 1.0, "{}", spread(&fence, FENCE_ROWS - 1));
    }

    #[test]
    fn a_wall_fades_out_at_its_top_and_bottom() {
        let mut walls = Vec::new();
        let profile = Profile { rows: vec![(1.0, -0.1), (1.0, 0.2), (0.9, 0.7), (0.7, 1.0)], spans: Vec::new(), rising: false };
        wall(&mut walls, &profile, (36.0, -115.0), 24_000.0, [10, 20, 30], 0.5, &|_, _| Some(1000.0));
        let (mut lowest, mut highest) = (f64::MAX, f64::MIN);
        for vertex in &walls {
            let world = DVec3::from_array(vertex.position.high.map(f64::from)) + DVec3::from_array(vertex.position.low.map(f64::from));
            let (latitude, longitude, altitude) = geo::world_to_geo(world);
            let distance = geo::great_circle_distance_m(36.0, -115.0, latitude, longitude);
            (lowest, highest) = (lowest.min(altitude), highest.max(altitude));
            // Clear at the bottom edge and at the top, solid in between.
            let edge = (altitude - (1000.0 - 2400.0)).abs() < 1.0 || (altitude - 25_000.0).abs() < 1.0;
            assert_eq!(vertex.color[3] == 0, edge, "alpha {} at {altitude}", vertex.color[3]);
            assert!(distance < 24_010.0 && distance > 0.69 * 24_000.0, "{distance}");
        }
        // It stands on the ground at the rim; its height follows its radius.
        assert!((lowest + 1400.0).abs() < 1.0 && (highest - 25_000.0).abs() < 1.0, "{lowest} {highest}");
    }

    #[test]
    fn the_bundled_model_gives_the_walls_their_shape() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/meshes/Core.ThreatRing.obj");
        let profile = Profile::from_mesh(&acmi_render::mesh::load_model(&path).unwrap()).unwrap();
        assert!((2..=MAX_WALL_ROWS).contains(&profile.rows.len()));
        // From just below the ground at full radius up to the top, leaning in.
        let (bottom, top) = (profile.rows[0], profile.rows[profile.rows.len() - 1]);
        assert!(bottom.1 <= 0.0 && bottom.0 > 0.95, "{bottom:?}");
        // The model is about 1.1 times as tall as its radius: kept, not stretched.
        assert!((top.1 - 1.096).abs() < 0.01 && top.0 < 0.9, "{top:?}");
        assert!(profile.rows.windows(2).all(|pair| pair[0].1 < pair[1].1));
        assert_eq!((profile.fade(0), profile.fade(profile.rows.len() - 1) < 1e-3), (0.0, true));
        // A model with no height has no cross-section.
        assert_eq!(Profile::from_mesh(&CpuMesh { vertices: Vec::new(), radius: 0.0 }), None);
    }

    #[test]
    fn a_detection_range_is_a_low_pale_fence() {
        let flat = |_: f64, _: f64| None;
        let sites = [site("Enemies", 0)];
        let profile = Profile::default();
        let walls = |ranges| {
            let settings = Threats { style: ThreatStyle::Wall, ranges, ..Threats::default() };
            geometry(&sites, &settings, &[], None, &profile, &flat).walls
        };
        let (engagement, fence) = (walls(ThreatRanges::Engagement), walls(ThreatRanges::Detection));
        // Dashes: one stretch of wall each, two triangles per row.
        assert_eq!(fence.len(), FENCE_DASHES * (FENCE_ROWS - 1) * 6);
        // Solid at the ground, gone at the top, and paler than the site's colour.
        let most = fence.iter().map(|vertex| vertex.color[3]).max().unwrap();
        assert_eq!(fence[0].color[3], most);
        assert!(fence.iter().any(|vertex| vertex.color[3] == 0));
        assert!(fence[0].color[1] > engagement[0].color[1] && fence[0].color[2] > engagement[0].color[2]);
        // Far lower than the threat ring model stands at the same range.
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/meshes");
        let ring = Profile::from_mesh(&acmi_render::mesh::load_model(&folder.join("Core.ThreatRing.obj")).unwrap()).unwrap();
        let top = |profile: &Profile| profile.rows[profile.rows.len() - 1].1;
        assert!(top(&Profile::fence()) < top(&ring) / 10.0);
    }

}
