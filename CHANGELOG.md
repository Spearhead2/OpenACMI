# Changelog

All notable changes to OpenACMI will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

---

## [v0.4.4] - 2026-12-15

### Fixed
- The target lock line keeps the same thickness and the same dashes along its whole length. Seen running away from the camera, it used to be thick with long dashes at the near end and thin with short ones at the far end

---

## [v0.4.3] - 2026-12-15

### Added

- **Target locks.** When an object has another locked, a thick, half-transparent dashed line flows from it to its target, in the colour of the one holding the lock. Two objects that have locked each other each get their own line, side by side. Switch it off with **Target locks** under **Show** in the View panel.
- **Light and dark themes.** Three buttons at the right end of the menu bar switch the interface between light, dark, and whatever the system is set to.
- **Falcon BMS steerpoints in the 3D view.** Drop a pilot's `callsign.ini` on the window, or use **File › Import Falcon BMS Steerpoints…**, and OpenACMI asks what the file is and which theatre it was flown in. It then draws the flight plan, the target points, the map lines and the preplanned threats over the world. Switch them off or remove them under **Show** in the View panel.

---

## [v0.4.2] - 2026-12-01

### Added
- Edit Object can give a ground unit, ship or static object an air-defence system by hand: any system from the Air Defence Database, or none at all, whatever its name says. The choice is saved with the recording (as an `AirDefenceSystem` property)
- The timeline shows when the primary object is within reach of another side's air defences: an amber band while it is within detection range and a taller red one while it is within engagement range and under the system's ceiling. "In Threat Envelope (Timeline)" in the View panel switches it. The Telemetry panel lists the systems it is in reach of right now, with the distance to each, in red when it is within engagement range
- The timeline lights up the part of the recording the primary object is in the world for, and frames the secondary object's, when they are not there from start to end

### Changed
- The line between the primary and the secondary object is turquoise (a colour you chose yourself in Preferences is kept), and is drawn only while both objects are in the world
- The timeline is taller, and its head is a hairline with a pointer, at the exact time
- Estimated values in the Telemetry panel no longer carry a DERIVED tag: they are still amber and start with ≈

---

## [v0.4.1] - 2026-12-01

### Changed
- A site's detection range is now marked by a low fence of fine dashes, paler than the site's colour and fading upwards from the ground, so that it is easy to tell from the tall wall at the engagement range. It used to be a second, fainter wall
- The threat ring model is redrawn

### Fixed
- The top of a threat ring's wall is level. Over hills and mountains it used to rise and fall with the ground below it; now only the foot of the wall follows the terrain

---

## [v0.4.0] - 2026-11-30

### Added
- Threat rings around air-defence sites: how far each can shoot (engagement range) and see (detection range), from a list of 50 SAMs, guns and radars in `assets/threats.toml` matched to objects by name. Choose either range or both, and draw them with the threat ring model (a wall that fades out at its top and bottom, scaled evenly to the range), as a circle laid on the terrain, or both. Switch them per side in the View panel; opacity and "selected objects only" are in Preferences. The ranges are approximate public figures
- A **Data** menu with the Air Defence Database: a window to look through the systems, change their ranges and names to match, and add your own. Changes apply at once and are saved to a `threats.toml` beside the settings file; the shipped list is never altered, and a changed entry can be reset
- Sites of one side standing together share one detection ring, at the furthest range among them ("Merge nearby sites", on by default)
- Pointing at an object highlights it, and its threat rings with it
- The Telemetry panel shows an air-defence unit's system, ranges and ceiling
- A recording's own `EngagementRange` is used in place of the list's figure

---

## [v0.3.1] - 2026-11-24

### Changed
- The bundled generic shapes: the bomb, human, missile, helicopter, torpedo and vehicle are redrawn

### Removed
- Seven bundled shapes are withdrawn: artillery, infantry, pyramid, rocket pod, FPU-610 drop tank, whale and an unused fixed-wing placeholder. Objects that used them fall back to the nearest remaining shape. A copy updated from an earlier version deletes these files when it starts

---

## [v0.3.0] - 2026-11-20

### Added
- Updates: OpenACMI checks GitHub for a newer release when it starts and shows a notice in the corner of the 3D view, with buttons to install it, read the release notes or dismiss it. Installing downloads the release, checks it against its published SHA-256 and replaces the program's files in the background; the new version runs after a restart
- An About menu, with the version, the switch for the update check and "Check for Updates Now"

---

## [v0.2.2] - 2026-11-20

### Fixed
- Lakes above sea level were drawn as land. The Great Lakes and 56 other large lakes around the world are now water, among them Victoria, Tanganyika, Malawi, Baikal, Great Bear, Great Slave, Winnipeg, Titicaca, Ladoga and Onega

---

## [v0.2.1] - 2026-11-19

### Added
- A night sky of real stars: the 9,096 stars of the Yale Bright Star Catalogue, placed for the recorded date and time, with their brightness and colour, dimmed by the air and hidden by daylight. Switch it in the View panel; brightness is in Preferences
- Preferences shows how much disk space the downloaded terrain and imagery tiles take, with buttons to clear them and to open the folder

---

## [v0.2.0] - 2026-11-19

### Added
- A head-up display in the cockpit view of an aircraft, drawn on a plane fixed to the airframe
- A simpler display in the cockpit view of a weapon: a reticle around the nose, flight path marker, Mach, airspeed, altitude and the box on the secondary object
- Zoom in the cockpit view by holding the right mouse button and turning the wheel
- `export_map`, a command-line tool that exports a flat map picture of any latitude / longitude box in the satellite look or an elevation colour scheme

### Fixed
- Pale rectangles in deep water: sea tiles that hold the flat water surface now take their depth from coarser tiles
- Around the Dead Sea: the Arava and the plain of Sodom were drawn as sea, the evaporation ponds south of the Dead Sea were missing, and the Yarmouk gorge showed a sliver of false water

---

## [v0.1.1] - 2026-11-18

### Added
- Windows file association: open `.acmi`, `.zip.acmi` and `.txt.acmi` recordings with OpenACMI by double-click, from Preferences or with `--associate` / `--remove-association`
- Object size settings in Preferences: switch the enlargement of distant objects on or off, limit it, keep objects at real size within a chosen distance, set the size of weapons and static objects, and scale all models
- Generic shapes for helicopters, rotors, torpedoes, infantry, artillery, parachutists, drop tanks and rocket pods

### Fixed
- Falcon BMS recordings opened with hours of nothing before the action: the starting state BMS writes before its first time marker is now attached to the first frame
- Land below sea level around the Caspian Sea was drawn as ocean, and the sea itself was coloured in squares

---

## [v0.1.0] - 2026-11-12

Initial source release. OpenACMI is now written in Rust, on wgpu and egui.

### Added
- ACMI 2.x parser that keeps every property of every object as a time series, with lossless loading, Save As and CSV export of an object's telemetry
- Plain and zip-compressed recordings, detected from the file's contents
- Real-time telemetry client, including the password handshake
- 3D globe with country borders, latitude / longitude grid and a physically based atmosphere
- Streamed 3D terrain from open elevation data, with correct handling of land below sea level
- Streamed satellite imagery, and five elevation colour schemes as alternatives
- Sun position from the recording's date and time
- Object models in `.glb` and `.obj`, matched by name and type, with normals regenerated on load
- Ribbon trails for aircraft and helicopters that show roll; line trails and altitude lines for everything else
- Telemetry panels for a primary and a secondary object
- Graph panels for each, and a comparison graph with distance, closure rate, bearing to target and altitude difference
- Estimates of IAS, CAS, TAS, Mach, G and AOA where a recording lacks them, always marked as derived
- Event log and timeline marks
- Panels that dock to any side of the 3D view or float
- Global orbit, tracking, cockpit and free-flight cameras
- Editing of an object's identity and 3D model from a right-click menu
- Preferences window; window, panel layout and settings remembered between runs
- Windows release build

---

[v0.4.4]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.4.4
[v0.4.3]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.4.3
[v0.4.2]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.4.2
[v0.4.1]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.4.1
[v0.4.0]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.4.0
[v0.3.1]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.3.1
[v0.3.0]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.3.0
[v0.2.2]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.2.2
[v0.2.1]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.2.1
[v0.2.0]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.2.0
[v0.1.1]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.1.1
[v0.1.0]: https://github.com/Spearhead2/OpenACMI/releases/tag/v0.1.0
