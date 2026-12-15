//! Falcon BMS mission data: the steerpoints, lines and preplanned threats a
//! pilot's `callsign.ini` holds (the file the data cartridge is saved to).
//!
//! The file places everything in the simulator's own coordinates: feet north
//! and east of the theatre's south-west corner. Each theatre says how that
//! flat map sits on the Earth in its `NewTerrain/Theater.txt`, as a
//! transverse Mercator projection, and [`Theater`] undoes it.

use std::path::Path;

const FEET: f64 = 0.3048;
// WGS 84.
const A: f64 = 6_378_137.0;
const E2: f64 = 0.006_694_379_990_141_316;

/// A place in the simulator's coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub north_ft: f64,
    pub east_ft: f64,
    /// Height above sea level.
    pub alt_ft: f64,
}

/// One steerpoint of the flight plan, or a single target point.
#[derive(Debug, Clone, PartialEq)]
pub struct Steerpoint {
    /// As the cockpit numbers it, from 1.
    pub number: u32,
    pub at: Point,
    /// What the flight does there. Below zero for a point that is not part
    /// of the flight plan.
    pub action: i32,
    /// Empty when the file gives none.
    pub name: String,
}

/// A preplanned threat: a place with a circle around it.
#[derive(Debug, Clone, PartialEq)]
pub struct Threat {
    pub number: u32,
    pub at: Point,
    pub range_nm: f64,
    pub name: String,
}

/// What a `callsign.ini` says about the world outside the cockpit.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dtc {
    /// Steerpoints 1 to 24 and the target points after them, in file order.
    pub steerpoints: Vec<Steerpoint>,
    pub weapon_targets: Vec<Steerpoint>,
    pub threats: Vec<Threat>,
    /// The lines drawn on the map display, each a run of points.
    pub lines: Vec<Vec<Point>>,
}

impl Dtc {
    /// The steerpoints flown in order: those with something to do at them.
    pub fn route(&self) -> impl Iterator<Item = &Steerpoint> {
        self.steerpoints.iter().filter(|point| point.number <= ROUTE_POINTS && point.action >= 0)
    }

    pub fn is_empty(&self) -> bool {
        self.steerpoints.is_empty() && self.weapon_targets.is_empty() && self.threats.is_empty() && self.lines.is_empty()
    }
}

/// Steerpoints the flight plan can use.
const ROUTE_POINTS: u32 = 24;
/// Points in each of the map display's lines.
const POINTS_PER_LINE: usize = 6;
/// The cockpit's number of the first preplanned threat and first line point.
const FIRST_THREAT: u32 = 56;

/// Whether `text` is a Falcon BMS `callsign.ini` with mission data in it.
pub fn looks_like_dtc(text: &str) -> bool {
    text.lines().any(|line| line.trim().eq_ignore_ascii_case("[STPT]"))
}

/// Reads the `[STPT]` section. Entries that are not set are left out.
pub fn parse_dtc(text: &str) -> Dtc {
    let mut dtc = Dtc::default();
    let mut line_points: Vec<(usize, Point)> = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_section = line.eq_ignore_ascii_case("[STPT]");
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| in_section) else { continue };
        let Some((kind, index)) = key.trim().rsplit_once('_') else { continue };
        let Ok(index) = index.parse::<u32>() else { continue };
        let mut fields = value.splitn(5, ',').map(str::trim);
        let mut number = || fields.next().and_then(|field| field.parse::<f64>().ok());
        let (Some(north_ft), Some(east_ft), Some(down_ft)) = (number(), number(), number()) else { continue };
        // The simulator leaves unused entries at its origin.
        if north_ft == 0.0 && east_ft == 0.0 {
            continue;
        }
        let at = Point { north_ft, east_ft, alt_ft: -down_ft };
        let fourth = number();
        let name = fields.next().filter(|name| !name.eq_ignore_ascii_case("Not set")).unwrap_or_default().to_owned();
        match kind.to_ascii_lowercase().as_str() {
            "target" => dtc.steerpoints.push(Steerpoint { number: index + 1, at, action: fourth.map_or(-1, |v| v as i32), name }),
            "wpntarget" => dtc.weapon_targets.push(Steerpoint { number: index + 1, at, action: -1, name }),
            "ppt" => dtc.threats.push(Threat { number: FIRST_THREAT + index, at, range_nm: fourth.unwrap_or(0.0).max(0.0), name }),
            "linestpt" => line_points.push((index as usize, at)),
            _ => {}
        }
    }
    line_points.sort_by_key(|(index, _)| *index);
    for chunk in line_points.chunk_by(|a, b| a.0 / POINTS_PER_LINE == b.0 / POINTS_PER_LINE) {
        if chunk.len() >= 2 {
            dtc.lines.push(chunk.iter().map(|(_, point)| *point).collect());
        }
    }
    dtc
}

/// How one theatre's flat map sits on the Earth.
#[derive(Debug, Clone, PartialEq)]
pub struct Theater {
    pub name: String,
    pub center_latitude: f64,
    pub center_longitude: f64,
    /// The projection's central meridian, in degrees.
    lon_0: f64,
    /// Scale on the central meridian.
    k: f64,
    /// Metres added to eastings and northings.
    x_0: f64,
    y_0: f64,
}

impl Theater {
    /// A theatre `size_km` across, centred on a place, the way the
    /// simulator's own tools lay one out.
    pub fn centered(name: &str, latitude: f64, longitude: f64, size_km: f64) -> Self {
        let (k, half) = (0.9996, size_km * 500.0);
        Self {
            name: name.to_owned(),
            center_latitude: latitude,
            center_longitude: longitude,
            lon_0: longitude,
            k,
            x_0: half,
            y_0: half - k * meridian_arc(latitude.to_radians()),
        }
    }

    /// The theatres every installation has, for when its files are not at hand.
    pub fn built_in() -> Vec<Self> {
        vec![Self::centered("KTO", 38.5, 127.5, 1024.0), Self::centered("ITO", 32.0, 35.0, 1024.0)]
    }

    /// Reads a theatre's `NewTerrain/Theater.txt`.
    pub fn parse(text: &str) -> Option<Self> {
        let field = |key: &str| {
            text.lines().filter_map(|line| line.split_once('=')).find(|(name, _)| name.trim().eq_ignore_ascii_case(key)).map(|(_, value)| value.trim())
        };
        let number = |key: &str| field(key)?.parse::<f64>().ok();
        let name = field("Theater name")?;
        let mut theater =
            Self::centered(name, number("Center latitude")?, number("Center longitude")?, number("Theater size in KM").unwrap_or(1024.0));
        // The projection itself, where the file spells it out.
        let projection = text.lines().find_map(|line| line.trim().strip_prefix("Projection string=")).unwrap_or_default();
        if !projection.is_empty() && !projection.contains("+proj=tmerc") {
            return None;
        }
        for (key, value) in projection.split_whitespace().filter_map(|token| token.strip_prefix('+')?.split_once('=')) {
            let Ok(value) = value.parse::<f64>() else { continue };
            match key {
                "lon_0" => theater.lon_0 = value,
                "k" | "k_0" => theater.k = value,
                "x_0" => theater.x_0 = value,
                "y_0" => theater.y_0 = value,
                _ => {}
            }
        }
        Some(theater)
    }

    /// Latitude and longitude, in degrees, of a place in the simulator's
    /// coordinates.
    pub fn to_geo(&self, north_ft: f64, east_ft: f64) -> (f64, f64) {
        // Snyder, "Map Projections: A Working Manual", equations 8-17 to 8-25.
        let e4 = E2 * E2;
        let e6 = e4 * E2;
        let mu = (north_ft * FEET - self.y_0) / self.k / (A * (1.0 - E2 / 4.0 - 3.0 * e4 / 64.0 - 5.0 * e6 / 256.0));
        let e1 = (1.0 - (1.0 - E2).sqrt()) / (1.0 + (1.0 - E2).sqrt());
        let phi1 = mu
            + (3.0 * e1 / 2.0 - 27.0 * e1.powi(3) / 32.0) * (2.0 * mu).sin()
            + (21.0 * e1 * e1 / 16.0 - 55.0 * e1.powi(4) / 32.0) * (4.0 * mu).sin()
            + (151.0 * e1.powi(3) / 96.0) * (6.0 * mu).sin()
            + (1097.0 * e1.powi(4) / 512.0) * (8.0 * mu).sin();
        let ep2 = E2 / (1.0 - E2);
        let (sin, cos) = phi1.sin_cos();
        let tan = sin / cos;
        let (c, t) = (ep2 * cos * cos, tan * tan);
        let curve = 1.0 - E2 * sin * sin;
        let n = A / curve.sqrt();
        let r = A * (1.0 - E2) / curve.powf(1.5);
        let d = (east_ft * FEET - self.x_0) / (n * self.k);
        let latitude = phi1
            - (n * tan / r)
                * (d * d / 2.0 - (5.0 + 3.0 * t + 10.0 * c - 4.0 * c * c - 9.0 * ep2) * d.powi(4) / 24.0
                    + (61.0 + 90.0 * t + 298.0 * c + 45.0 * t * t - 252.0 * ep2 - 3.0 * c * c) * d.powi(6) / 720.0);
        let longitude = (d - (1.0 + 2.0 * t + c) * d.powi(3) / 6.0
            + (5.0 - 2.0 * c + 28.0 * t - 3.0 * c * c + 8.0 * ep2 + 24.0 * t * t) * d.powi(5) / 120.0)
            / cos;
        (latitude.to_degrees(), self.lon_0 + longitude.to_degrees())
    }
}

/// Metres along a meridian from the equator to a latitude, in radians.
fn meridian_arc(phi: f64) -> f64 {
    let e4 = E2 * E2;
    let e6 = e4 * E2;
    A * ((1.0 - E2 / 4.0 - 3.0 * e4 / 64.0 - 5.0 * e6 / 256.0) * phi - (3.0 * E2 / 8.0 + 3.0 * e4 / 32.0 + 45.0 * e6 / 1024.0) * (2.0 * phi).sin()
        + (15.0 * e4 / 256.0 + 45.0 * e6 / 1024.0) * (4.0 * phi).sin()
        - (35.0 * e6 / 3072.0) * (6.0 * phi).sin())
}

/// The theatres of the Falcon BMS installation `file` lies in, read from
/// their own files. Empty when the file is somewhere else.
pub fn installed_theaters(file: &Path) -> Vec<Theater> {
    let subfolders = |folder: &Path| -> Vec<std::path::PathBuf> {
        let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
        entries.map(|entry| entry.path()).filter(|path| path.is_dir()).collect()
    };
    for root in file.ancestors().skip(1) {
        let data = root.join("Data");
        if !data.join("TerrData").is_dir() {
            continue;
        }
        // The stock theatre is in Data itself, the others in "Add-On" folders.
        let mut homes = vec![data.clone()];
        homes.extend(subfolders(&data).into_iter().filter(|path| {
            path.file_name().is_some_and(|name| name.to_string_lossy().to_ascii_lowercase().starts_with("add-on"))
        }));
        let mut theaters: Vec<Theater> = homes
            .iter()
            .flat_map(|home| subfolders(&home.join("TerrData")))
            .filter_map(|terrain| std::fs::read_to_string(terrain.join("NewTerrain").join("Theater.txt")).ok())
            .filter_map(|text| Theater::parse(&text))
            .collect();
        theaters.dedup_by(|a, b| a.name == b.name);
        return theaters;
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "[EWS]\ntarget_0=1, 2, 3, 0, Not this one\n[STPT]\n\
        target_0=1402191.5, 1569470.375, -703.4, 1, Not set\n\
        target_1=1402191.5, 1592430.25, -773.7, 0, Not set\n\
        target_2=0.000000, 0.000000, 0.000000, -1, Not set\n\
        target_14=1034889.0, 1633510.125, -1397.03, -1, Range 700 RNG F-4 Wreck\n\
        ppt_0=1402300.875, 1570452.0, -707.0, 0.1, B6\n\
        ppt_4=0.000000, 0.000000, 0.000000, 0.000000,\n\
        lineSTPT_0=10, 20, -0.0\nlineSTPT_1=30, 40, -5\nlineSTPT_2=0, 0, 0\n\
        lineSTPT_6=50, 60, 0\n\
        lineSTPT_12=1, 1, 0\nlineSTPT_13=2, 2, 0\nlineSTPT_14=3, 3, 0\n\
        [Radio]\nUHF_1=297500\n";

    #[test]
    fn reads_only_what_is_set_in_the_steerpoint_section() {
        assert!(looks_like_dtc(SAMPLE));
        assert!(!looks_like_dtc("[EWS]\nBingo=1"));
        let dtc = parse_dtc(SAMPLE);
        assert_eq!(dtc.steerpoints.len(), 3);
        assert_eq!(dtc.steerpoints[0].number, 1);
        assert_eq!(dtc.steerpoints[0].at.alt_ft, 703.4);
        assert_eq!(dtc.steerpoints[0].name, "");
        assert_eq!((dtc.steerpoints[2].number, dtc.steerpoints[2].name.as_str()), (15, "Range 700 RNG F-4 Wreck"));
        // Only the two with something to do are flown.
        assert_eq!(dtc.route().count(), 2);
        assert_eq!(dtc.threats.len(), 1);
        assert_eq!((dtc.threats[0].number, dtc.threats[0].range_nm, dtc.threats[0].name.as_str()), (56, 0.1, "B6"));
        // A line needs two points; lines do not join each other.
        assert_eq!(dtc.lines.iter().map(Vec::len).collect::<Vec<_>>(), [2, 3]);
    }

    #[test]
    fn a_theater_file_gives_the_built_in_projection() {
        let text = "Theater name=ITO\nTheater size in KM=1024\nMap size in pixels=32768\nCenter latitude=32\nCenter longitude=35\n\
            Projection string=+proj=tmerc +lon_0=35 +ellps=WGS84 +k=0.9996 +units=m +x_0=512000 +y_0=-3.02844e+06";
        let parsed = Theater::parse(text).unwrap();
        let built_in = Theater::built_in().into_iter().find(|theater| theater.name == "ITO").unwrap();
        assert_eq!(parsed.name, "ITO");
        // The file rounds its offset to six figures.
        assert!((parsed.y_0 - built_in.y_0).abs() < 5.0, "{} against {}", parsed.y_0, built_in.y_0);
        assert_eq!((parsed.lon_0, parsed.k, parsed.x_0), (built_in.lon_0, built_in.k, built_in.x_0));
        assert!(Theater::parse("Theater name=X\nCenter latitude=1\nCenter longitude=1\nProjection string=+proj=lcc").is_none());
    }

    #[test]
    fn the_middle_of_the_map_is_the_centre_of_the_theater() {
        for theater in Theater::built_in() {
            let half_ft = 512_000.0 / FEET;
            let (latitude, longitude) = theater.to_geo(half_ft, half_ft);
            assert!((latitude - theater.center_latitude).abs() < 1e-6, "{latitude}");
            assert!((longitude - theater.center_longitude).abs() < 1e-9, "{longitude}");
        }
    }

    #[test]
    fn airbases_land_where_they_are() {
        let israel = Theater::centered("ITO", 32.0, 35.0, 1024.0);
        // Nevatim and Hatzerim, as a pilot's file places them.
        let (latitude, longitude) = israel.to_geo(1_391_307.25, 1_683_663.0);
        assert!((latitude - 31.208).abs() < 0.01 && (longitude - 35.012).abs() < 0.01, "{latitude}, {longitude}");
        let (latitude, longitude) = israel.to_geo(1_402_300.875, 1_570_452.0);
        assert!((latitude - 31.233).abs() < 0.02 && (longitude - 34.663).abs() < 0.02, "{latitude}, {longitude}");
    }
}
