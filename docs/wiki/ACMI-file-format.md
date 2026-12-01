# ACMI file format

This page describes the ACMI 2.x flight-recording format as OpenACMI reads and writes it. It is written by the OpenACMI project in its own words, from how the program behaves.

ACMI is Tacview's format. The authoritative specification is Tacview's own [Technical Reference - ACMI flight recordings](https://www.tacview.net/documentation/acmi/en/). Where this page and that document disagree, theirs is right about the format and this page is right about what OpenACMI does.

Properties that OpenACMI adds on top of the standard are listed on [OpenACMI extensions](OpenACMI-extensions).

## At a glance

An ACMI file is plain text, one statement per line:

```text
FileType=text/acmi/tacview
FileVersion=2.2
0,ReferenceTime=2026-11-12T10:00:00Z
0,ReferenceLongitude=-116,ReferenceLatitude=36
#0
a1,T=0.6|0.62|6000|35|4|90,Type=Air+FixedWing,Name=F-16C,Pilot=Viper 1-1,Coalition=Allies,Color=Blue
c2,T=1.05|0.5|555,Type=Ground+AntiAircraft,Name=SA-6,Coalition=Enemies,Color=Red
#0.2
a1,T=0.6004|0.6201|6002|35.5|4|90.4,IAS=180
#12.4
e1,T=0.64|0.39|6365,Type=Weapon+Missile,Name=AIM-120C,Color=Blue
#31
-e1
0,Event=Destroyed|e1|
```

- Two header lines say what the file is.
- A line starting with `#` begins a moment in time.
- A line starting with an id sets properties of that object at that moment.
- A line starting with `-` removes an object.
- Object `0` is the recording itself.

## Files

| | |
|---|---|
| Extension | `.acmi` |
| Text encoding | UTF-8. A byte-order mark at the start is accepted |
| Line endings | LF or CRLF |
| Compression | A file may be a zip archive holding one ACMI text file, usually named `.zip.acmi`. OpenACMI recognises an archive by its content, not its name |
| Versions | Any 2.x (`FileVersion` from 2.0 up to, not including, 3.0). Other versions are refused |

OpenACMI saves ACMI 2.2, as plain text or as a zip archive.

## Header

The first two statements must be:

```text
FileType=text/acmi/tacview
FileVersion=2.2
```

A file with a different `FileType`, or with no header at all, is not opened. Anything before the header is skipped.

## Lines

| Line starts with | Meaning |
|---|---|
| `//` | Comment. Ignored |
| `#` | Time marker: the seconds that follow are the time of everything up to the next marker |
| `-` | Removal of the object whose id follows |
| `0,` | Properties of the recording as a whole |
| an id and a comma | Properties of that object |

Blank lines are ignored. A line OpenACMI cannot make sense of is skipped and the rest of the file is still read.

### Object ids

An id is a hexadecimal number, without a prefix, up to 64 bits: `a1`, `3000102`. Id `0` is reserved for the recording itself.

An id may be used again after its object was removed. OpenACMI treats the later use as a new object.

### Properties

After the id come `Name=Value` pairs separated by commas:

```text
a1,Name=F-16C,Pilot=Viper 1-1,IAS=180
```

- A comma inside a value is written `\,`.
- A line that ends in `\` continues on the next line, which lets a value hold a line break.
- A property keeps its value until a later line changes it. A line only needs to mention what changed.
- Property names are case-sensitive.

Text properties hold their latest value. Numeric properties are kept as a series over time, and OpenACMI interpolates between samples of continuous quantities (speeds, angles, ratios) while flags and indices hold their last value.

A property OpenACMI does not know is kept, shown under "Other properties" in the Telemetry panel, and written back when the recording is saved. It is treated as a number if its first value reads as one, and as text otherwise.

## Time

```text
#47.13
```

The number is seconds, with any number of decimals, counted from the recording's `ReferenceTime`. Everything up to the next `#` line happens at that time. Markers normally increase through the file.

Some recorders, Falcon BMS among them, list every object's starting state before the first time marker and then count time from midnight. OpenACMI takes that opening state as belonging to the first marker, so such a recording does not begin with hours of nothing.

## The recording itself (object 0)

Lines for id `0` describe the recording. Three of them change how the rest is read:

| Property | Meaning |
|---|---|
| `ReferenceTime` | Date and time of second 0, in ISO 8601 UTC, such as `2026-11-12T10:00:00Z`. Gives the recording wall-clock time and places the sun |
| `ReferenceLongitude` | Degrees added to every longitude in the file |
| `ReferenceLatitude` | Degrees added to every latitude in the file |

The reference longitude and latitude let a file store small numbers near its area and keep precision.

Other properties of object 0 are free text about the recording, shown in the Session panel. Common ones are `Title`, `DataSource`, `DataRecorder`, `RecordingTime`, `Author`, `Category`, `Briefing`, `Debriefing` and `Comments`.

Object 0 also carries [events](#events).

## Object Transform: `T`

`T` holds the object transform information - where an object is and how it is turned. Its fields are separated by `|`, in one of four layouts:

| Layout | Used for |
|---|---|
| `Longitude\|Latitude\|Altitude` | Something that is only a point |
| `Longitude\|Latitude\|Altitude\|U\|V` | A point, with flat-world coordinates |
| `Longitude\|Latitude\|Altitude\|Roll\|Pitch\|Yaw` | Something with an attitude |
| `Longitude\|Latitude\|Altitude\|Roll\|Pitch\|Yaw\|U\|V\|Heading` | Attitude and flat-world coordinates |

| Field | Unit | Notes |
|---|---|---|
| Longitude, Latitude | degrees | Relative to `ReferenceLongitude` and `ReferenceLatitude` |
| Altitude | metres | Above mean sea level |
| Roll | degrees | Positive with the right wing down |
| Pitch | degrees | Positive with the nose up |
| Yaw | degrees | Clockwise from true north |
| U, V | metres | The simulator's own flat-world coordinates. OpenACMI does not use them: it draws on a globe |
| Heading | degrees | The heading in the flat world. OpenACMI uses it in place of yaw when yaw is missing |

A field left empty keeps its previous value, so an object that only climbs can send `T=||2100`.

## Removing an object

```text
-e1
```

The object is no longer in the world from the current time on. OpenACMI stops drawing it, ends its stretch on the timeline, and leaves its history in place so that playing backwards brings it back.

## Object types

`Type` is a list of tags joined by `+`, such as `Air+FixedWing` or `Ground+AntiAircraft`. Tags are case-sensitive. A tag OpenACMI does not know is ignored, and the full text stays available.

<!-- generated:tags -->
| Group | Tags |
|---|---|
| Class | `Air`, `Ground`, `Sea`, `Weapon`, `Sensor`, `Navaid`, `Misc` |
| Attributes | `Static`, `Heavy`, `Medium`, `Light`, `Minor` |
| Basic types | `FixedWing`, `Rotorcraft`, `Armor`, `AntiAircraft`, `Vehicle`, `Watercraft`, `Human`, `Biologic`, `Missile`, `Rocket`, `Bomb`, `Torpedo`, `Projectile`, `Beam`, `Decoy`, `Building`, `Bullseye`, `Waypoint` |
| Specific types | `Tank`, `Warship`, `AircraftCarrier`, `Submarine`, `Infantry`, `Parachutist`, `Shell`, `Bullet`, `Grenade`, `Flare`, `Chaff`, `SmokeGrenade`, `Aerodrome`, `Container`, `Shrapnel`, `Explosion` |
<!-- /generated:tags -->

From the tags OpenACMI puts every object into one of seven categories, which decide the visibility switches in the View panel, the generic 3D shape, and which objects can be air defences. The first rule that fits wins:

| Category | Rule |
|---|---|
| Aircraft | has `Air` |
| Weapon | has `Weapon` or `Projectile` |
| Ship | has `Sea` |
| Navaid | has `Navaid` |
| Static | has `Static`, `Building` or `Aerodrome` |
| Ground | has `Ground` |
| Other | anything else |

## Events

An event is a property of object 0:

```text
0,Event=Destroyed|e1|
0,Event=Message|a1|Viper 1-1 is bingo fuel
0,Event=Bookmark|Merge
```

The value is the kind of event, then the ids of the objects it is about, then free text, separated by `|`. The event happens at the current time.

| Kind | Meaning | In OpenACMI |
|---|---|---|
| `Message` | Something to tell the viewer | Event log |
| `Bookmark` | A moment worth returning to | Event log, yellow tick on the timeline |
| `Debug` | For the recorder's author | Event log |
| `LeftArea` | An object left the recorded area | Event log |
| `Destroyed` | An object was destroyed | Event log, red tick on the timeline |
| `TakenOff` | An aircraft took off | Event log, blue tick on the timeline |
| `Landed` | An aircraft landed | Event log, blue tick on the timeline |
| `Timeout` | A weapon ran out of time or energy | Event log |

Any other kind is kept and listed in the Event log under its own name.

Several exporters leave out the final `|` on events that are only about objects (`Destroyed|3f2`). OpenACMI reads the last field as an id in that case.

## Object properties

These are the properties OpenACMI knows by name, with the unit it reads them in. The notes are ours.

<!-- generated:properties -->
### Text

Hold their latest value.

| Property | Notes |
|---|---|
| `Name` | What it is: the aircraft or unit type, such as `F-16C`. Picks the 3D model and the air-defence system |
| `Type` | Its type tags, joined by `+`. See Object types |
| `AdditionalType` | Tags added to `Type` without replacing it |
| `Parent` | Id of the object it came from: the launcher of a weapon |
| `Next` | Id of the object that follows it, such as the next waypoint |
| `ShortName` | A short form of the name, for labels |
| `LongName` | A longer form of the name |
| `FullName` | The most complete form of the name |
| `CallSign` | Radio call sign |
| `Registration` | Aircraft registration |
| `Squawk` | Transponder code |
| `ICAO24` | Mode S address |
| `Pilot` | Who flies it |
| `Group` | The flight or group it belongs to |
| `Country` | Two-letter country code, such as `us` |
| `Coalition` | The side it is on |
| `Color` | The colour it is drawn in, such as `Red` or `Blue` |
| `Shape` | File name of the 3D model to draw it with |
| `AirDefenceSystem` | **OpenACMI extension.** The air-defence system it is, or `None`. See [OpenACMI extensions](OpenACMI-extensions) |
| `Debug` | Free text for the recorder's author |
| `Label` | Free text shown with the object |
| `FocusedTarget` | Id of the object it is looking at |
| `LockedTarget` | Id of the object it has locked. `LockedTarget2` to `LockedTarget9` are further locks |

### Ratios (0 to 1)

Parts of a whole: 0 is none or closed, 1 is all or fully open. Some run from -1 to 1.

| Property | Notes |
|---|---|
| `Importance` | How much the object matters, for a viewer that has to choose what to show |
| `Visible` | Whether it should be drawn |
| `Health` | 1 is intact, 0 is destroyed |
| `NR` |  |
| `NR2` |  |
| `AirBrakes` | Air brake position |
| `Flaps` | Flap position |
| `LandingGear` | Landing gear position: 1 is down |
| `LandingGearHandle` | Position of the gear handle in the cockpit |
| `Tailhook` | Arresting hook position |
| `Parachute` | Parachute deployment |
| `DragChute` | Drag chute deployment |
| `RollControlInput` | The pilot's stick input in roll. `Pitch…` and `Yaw…` likewise |
| `RollControlPosition` | Where the control ended up after the flight control system. `Pitch…` and `Yaw…` likewise |
| `RollTrimTab` | Trim in roll. `Pitch…` and `Yaw…` likewise |
| `AileronLeft` | Deflection of the left aileron |
| `AileronRight` | Deflection of the right aileron |
| `Elevator` | Elevator deflection |
| `Rudder` | Rudder deflection |
| `ENL` | Engine noise level, as glider loggers record it |
| `SpO2` | Blood oxygen saturation of the pilot |
| `Throttle` | Throttle position of the first engine. `Throttle2` is the second |
| `Afterburner` | Afterburner setting |

### Lengths (metres)

| Property | Notes |
|---|---|
| `Length` | Size of the object along its nose |
| `Width` | Size of the object across |
| `Height` | Size of the object upwards |
| `RadarRange` | How far its radar is looking |
| `Radius` | Size of an object that is drawn round |
| `AGL` | Height above the ground. OpenACMI estimates it from terrain when it is missing |
| `LockedTargetRange` | Distance to the locked target |
| `EngagementRange` | How far its weapons reach. Draws a threat ring, and wins over the Air Defence Database |
| `EngagementRange2` | Reach of a second weapon |
| `VerticalEngagementRange` | How high its weapons reach |
| `VerticalEngagementRange2` | How high a second weapon reaches |
| `LocalizerLateralDeviation` | Sideways distance from the localizer |
| `GlideslopeVerticalDeviation` | Vertical distance from the glideslope |

### Speeds (metres per second)

| Property | Notes |
|---|---|
| `IAS` | Indicated airspeed. Estimated when missing |
| `CAS` | Calibrated airspeed. Estimated when missing |
| `TAS` | True airspeed. Estimated when missing |
| `WindSpeed` | Speed of the wind at the object |

### Accelerations (g)

| Property | Notes |
|---|---|
| `VerticalGForce` | Load factor along the lift axis. Estimated when missing |
| `LongitudinalGForce` | Acceleration along the nose |
| `LateralGForce` | Acceleration sideways |

### Angles (degrees)

| Property | Notes |
|---|---|
| `AOA` | Angle of attack. Estimated when missing, if the attitude is recorded |
| `AOS` | Angle of sideslip |
| `HDG` | True heading |
| `HDM` | Magnetic heading |
| `RadarAzimuth` | Where its radar points, left and right of the nose |
| `RadarElevation` | Where its radar points, above and below the nose |
| `RadarRoll` | Roll of its radar's scan |
| `RadarHorizontalBeamwidth` | Width of the radar's scan |
| `RadarVerticalBeamwidth` | Height of the radar's scan |
| `LockedTargetAzimuth` | Direction to the locked target, left and right |
| `LockedTargetElevation` | Direction to the locked target, up and down |
| `LocalizerAngularDeviation` | Angle off the localizer |
| `GlideslopeAngularDeviation` | Angle off the glideslope |
| `WindDirection` | Direction of the wind at the object |
| `WindPitch` | Vertical angle of the wind |
| `PilotHeadRoll` | Where the pilot's head is turned. `…Pitch` and `…Yaw` likewise |
| `PilotEyeGazePitch` | Where the pilot is looking. `…Yaw` likewise |

### Other numbers

Numbers with a unit of their own, or none.

| Property | Notes |
|---|---|
| `Mach` | Mach number. Estimated when missing |
| `AltimeterSetting` | Pressure set on the altimeter |
| `QNH` | Sea-level pressure |
| `EngineRPM` | Speed of the first engine. `EngineRPM2` is the second |
| `RotorRPM` | Speed of the first rotor. `RotorRPM2` is the second |
| `FuelWeight` | Fuel on board, by weight |
| `FuelVolume` | Fuel on board, by volume |
| `HeartRate` | The pilot's heart rate |

### Flags (0 or 1)

Off or on. Hold their last value.

| Property | Notes |
|---|---|
| `Disabled` | Out of action without being destroyed |
| `OnGround` | On the ground, not flying |
| `TriggerPressed` | The trigger is held |

### Indices (whole number)

One of several numbered choices. Hold their last value.

| Property | Notes |
|---|---|
| `Slot` | Its place in its group |
| `RadarMode` | The radar's mode: 0 is off |
| `LockedTargetMode` | The kind of lock: 0 is none |
| `EngagementMode` | Whether its weapons are engaging: 0 is not |
| `EngagementMode2` | The same for a second weapon |
<!-- /generated:properties -->

### Who launched a weapon

A weapon can name its launcher in `Parent`. When it does not, OpenACMI guesses: the nearest platform at the moment the weapon appears, if one is plausibly close. Shells are left without a parent.

## Real-time telemetry

A simulator can send the same text over a network connection as it is produced. After a short handshake the stream is an ACMI file that never ends: header, object 0, then time markers and object lines. See [Real-time telemetry](Real-time-telemetry).

## What OpenACMI does not read

- Versions other than 2.x.
- The flat-world `U` and `V` coordinates, beyond accepting them.
- Tags and event kinds it does not know have no special handling. They are kept as text.

## See also

- [OpenACMI extensions](OpenACMI-extensions): properties OpenACMI adds.
- [Supported simulators](Supported-simulators): how each source's recordings differ.
- [Editing and saving](Editing-and-saving): changing a recording and writing it back.
