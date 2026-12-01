"""Fills in the generated tables of the wiki pages in docs/wiki.

Some tables are generated, so that the pages list exactly what OpenACMI
reads and ships:

    ACMI-file-format.md       properties   crates/acmi-core/src/props.rs
                              tags         crates/acmi-core/src/tags.rs
    Air-Defence-Database.md   systems      assets/threats.toml

Run it after changing any of those files:

    python tools/build_wiki_tables.py

With --check it changes nothing and fails if a page is out of date.

The text between `<!-- generated:NAME -->` and `<!-- /generated:NAME -->`
is replaced; everything else on a page is written by hand. The NOTES
below are ours too: a property without one is listed with no note.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WIKI = ROOT / "docs/wiki"

# How each kind of property is described: (section title, unit, about).
KINDS = {
    "Text": ("Text", "", "Hold their latest value."),
    "RATIO": ("Ratios", "0 to 1", "Parts of a whole: 0 is none or closed, 1 is all or fully open. Some run from -1 to 1."),
    "METERS": ("Lengths", "metres", ""),
    "SPEED": ("Speeds", "metres per second", ""),
    "G": ("Accelerations", "g", ""),
    "DEGREES": ("Angles", "degrees", ""),
    "PLAIN": ("Other numbers", "", "Numbers with a unit of their own, or none."),
    "Flag": ("Flags", "0 or 1", "Off or on. Hold their last value."),
    "Index": ("Indices", "whole number", "One of several numbered choices. Hold their last value."),
}

NOTES = {
    # Text
    "Name": "What it is: the aircraft or unit type, such as `F-16C`. Picks the 3D model and the air-defence system",
    "Type": "Its type tags, joined by `+`. See Object types",
    "AdditionalType": "Tags added to `Type` without replacing it",
    "Parent": "Id of the object it came from: the launcher of a weapon",
    "Next": "Id of the object that follows it, such as the next waypoint",
    "ShortName": "A short form of the name, for labels",
    "LongName": "A longer form of the name",
    "FullName": "The most complete form of the name",
    "CallSign": "Radio call sign",
    "Registration": "Aircraft registration",
    "Squawk": "Transponder code",
    "ICAO24": "Mode S address",
    "Pilot": "Who flies it",
    "Group": "The flight or group it belongs to",
    "Country": "Two-letter country code, such as `us`",
    "Coalition": "The side it is on",
    "Color": "The colour it is drawn in, such as `Red` or `Blue`",
    "Shape": "File name of the 3D model to draw it with",
    "AirDefenceSystem": "**OpenACMI extension.** The air-defence system it is, or `None`. See [OpenACMI extensions](OpenACMI-extensions)",
    "Debug": "Free text for the recorder's author",
    "Label": "Free text shown with the object",
    "FocusedTarget": "Id of the object it is looking at",
    "LockedTarget": "Id of the object it has locked. `LockedTarget2` to `LockedTarget9` are further locks",
    # Ratios
    "Importance": "How much the object matters, for a viewer that has to choose what to show",
    "Visible": "Whether it should be drawn",
    "Health": "1 is intact, 0 is destroyed",
    "AirBrakes": "Air brake position",
    "Flaps": "Flap position",
    "LandingGear": "Landing gear position: 1 is down",
    "LandingGearHandle": "Position of the gear handle in the cockpit",
    "Tailhook": "Arresting hook position",
    "Parachute": "Parachute deployment",
    "DragChute": "Drag chute deployment",
    "RollControlInput": "The pilot's stick input in roll. `Pitch…` and `Yaw…` likewise",
    "RollControlPosition": "Where the control ended up after the flight control system. `Pitch…` and `Yaw…` likewise",
    "RollTrimTab": "Trim in roll. `Pitch…` and `Yaw…` likewise",
    "AileronLeft": "Deflection of the left aileron",
    "AileronRight": "Deflection of the right aileron",
    "Elevator": "Elevator deflection",
    "Rudder": "Rudder deflection",
    "ENL": "Engine noise level, as glider loggers record it",
    "SpO2": "Blood oxygen saturation of the pilot",
    "Throttle": "Throttle position of the first engine. `Throttle2` is the second",
    "Afterburner": "Afterburner setting",
    # Lengths
    "Length": "Size of the object along its nose",
    "Width": "Size of the object across",
    "Height": "Size of the object upwards",
    "RadarRange": "How far its radar is looking",
    "Radius": "Size of an object that is drawn round",
    "AGL": "Height above the ground. OpenACMI estimates it from terrain when it is missing",
    "LockedTargetRange": "Distance to the locked target",
    "EngagementRange": "How far its weapons reach. Draws a threat ring, and wins over the Air Defence Database",
    "EngagementRange2": "Reach of a second weapon",
    "VerticalEngagementRange": "How high its weapons reach",
    "VerticalEngagementRange2": "How high a second weapon reaches",
    "LocalizerLateralDeviation": "Sideways distance from the localizer",
    "GlideslopeVerticalDeviation": "Vertical distance from the glideslope",
    # Speeds
    "IAS": "Indicated airspeed. Estimated when missing",
    "CAS": "Calibrated airspeed. Estimated when missing",
    "TAS": "True airspeed. Estimated when missing",
    "WindSpeed": "Speed of the wind at the object",
    # g
    "VerticalGForce": "Load factor along the lift axis. Estimated when missing",
    "LongitudinalGForce": "Acceleration along the nose",
    "LateralGForce": "Acceleration sideways",
    # Angles
    "AOA": "Angle of attack. Estimated when missing, if the attitude is recorded",
    "AOS": "Angle of sideslip",
    "HDG": "True heading",
    "HDM": "Magnetic heading",
    "RadarAzimuth": "Where its radar points, left and right of the nose",
    "RadarElevation": "Where its radar points, above and below the nose",
    "RadarRoll": "Roll of its radar's scan",
    "RadarHorizontalBeamwidth": "Width of the radar's scan",
    "RadarVerticalBeamwidth": "Height of the radar's scan",
    "LockedTargetAzimuth": "Direction to the locked target, left and right",
    "LockedTargetElevation": "Direction to the locked target, up and down",
    "LocalizerAngularDeviation": "Angle off the localizer",
    "GlideslopeAngularDeviation": "Angle off the glideslope",
    "WindDirection": "Direction of the wind at the object",
    "WindPitch": "Vertical angle of the wind",
    "PilotHeadRoll": "Where the pilot's head is turned. `…Pitch` and `…Yaw` likewise",
    "PilotEyeGazePitch": "Where the pilot is looking. `…Yaw` likewise",
    # Other numbers
    "Mach": "Mach number. Estimated when missing",
    "AltimeterSetting": "Pressure set on the altimeter",
    "QNH": "Sea-level pressure",
    "EngineRPM": "Speed of the first engine. `EngineRPM2` is the second",
    "RotorRPM": "Speed of the first rotor. `RotorRPM2` is the second",
    "FuelWeight": "Fuel on board, by weight",
    "FuelVolume": "Fuel on board, by volume",
    "HeartRate": "The pilot's heart rate",
    # Flags
    "Disabled": "Out of action without being destroyed",
    "OnGround": "On the ground, not flying",
    "TriggerPressed": "The trigger is held",
    # Indices
    "Slot": "Its place in its group",
    "RadarMode": "The radar's mode: 0 is off",
    "LockedTargetMode": "The kind of lock: 0 is none",
    "EngagementMode": "Whether its weapons are engaging: 0 is not",
    "EngagementMode2": "The same for a second weapon",
}

# Properties whose note says they stand for a numbered run: listed once.
FOLDED = re.compile(
    r"^(LockedTarget[2-9]|Throttle2|EngineRPM2|RotorRPM2|(Pitch|Yaw)(ControlInput|ControlPosition|TrimTab)|PilotHead(Pitch|Yaw)|PilotEyeGazeYaw)$"
)

TAG_GROUPS = {"Class": "What kind of thing it is", "Attributes": "", "Basic types": "", "Specific types": ""}


def properties() -> str:
    source = (ROOT / "crates/acmi-core/src/props.rs").read_text(encoding="utf-8")
    body = source[source.index("known_props! {\n", source.index("const PLAIN")):]
    found: dict[str, list[str]] = {}
    for name, kind in re.findall(r'^\s+\w+ = "(\w+)" => (\w+);', body, flags=re.M):
        found.setdefault(kind, []).append(name)
    unknown = set(found) - set(KINDS)
    if unknown:
        sys.exit(f"props.rs has kinds this script does not know: {sorted(unknown)}")
    stale = set(NOTES) - {name for names in found.values() for name in names}
    if stale:
        sys.exit(f"NOTES names properties that props.rs no longer has: {sorted(stale)}")

    out = []
    for kind, (title, unit, about) in KINDS.items():
        names = [name for name in found.get(kind, []) if not FOLDED.match(name)]
        if not names:
            continue
        heading = f"### {title}" + (f" ({unit})" if unit else "")
        out += [heading, ""] + ([about, ""] if about else [])
        out += ["| Property | Notes |", "|---|---|"]
        out += [f"| `{name}` | {NOTES.get(name, '')} |" for name in names]
        out.append("")
    return "\n".join(out).rstrip()


def tags() -> str:
    source = (ROOT / "crates/acmi-core/src/tags.rs").read_text(encoding="utf-8")
    body = source[source.index("tags! {\n") : source.index("\n}\n", source.index("tags! {\n"))]
    out = ["| Group | Tags |", "|---|---|"]
    group = None
    groups: dict[str, list[str]] = {}
    for line in body.splitlines()[1:]:
        comment = re.match(r"\s*// (.+)", line)
        if comment:
            group = comment.group(1)
            continue
        groups.setdefault(group, []).extend(re.findall(r'= "(\w+)"', line))
    for group, names in groups.items():
        if group not in TAG_GROUPS:
            sys.exit(f"tags.rs has a group this script does not know: {group}")
        out.append(f"| {group} | " + ", ".join(f"`{name}`" for name in names) + " |")
    return "\n".join(out)


def systems() -> str:
    import tomllib

    listed = tomllib.loads((ROOT / "assets/threats.toml").read_text(encoding="utf-8"))["system"]

    def number(value) -> str:
        return "" if value is None else f"{value:g}"

    out = [
        f"{len(listed)} systems. Ranges are in kilometres and the ceiling in metres; an empty cell means the system has no such figure.",
        "",
        "| System | Engagement | Detection | Minimum | Ceiling | Names matched |",
        "|---|---|---|---|---|---|",
    ]
    for system in listed:
        cells = [number(system.get(key)) for key in ("engagement_km", "detection_km", "min_engagement_km", "max_altitude_m")]
        names = ", ".join(system["match"])
        out.append(f"| {system['name']} | " + " | ".join(cells) + f" | {names} |")
    return "\n".join(out)


PAGES = {
    "ACMI-file-format.md": {"properties": properties, "tags": tags},
    "Air-Defence-Database.md": {"systems": systems},
}


def main() -> None:
    stale = []
    for file, sections in PAGES.items():
        path = WIKI / file
        page = path.read_text(encoding="utf-8")
        built = page
        for name, build in sections.items():
            text = build()
            pattern = re.compile(rf"(<!-- generated:{name} -->\n).*?(<!-- /generated:{name} -->)", flags=re.S)
            if not pattern.search(built):
                sys.exit(f"{file} has no generated:{name} section")
            built = pattern.sub(lambda match: match.group(1) + text + "\n" + match.group(2), built)
        if built == page:
            continue
        if "--check" in sys.argv:
            stale.append(file)
        else:
            path.write_text(built, encoding="utf-8", newline="\n")
            print(f"wrote docs/wiki/{file}")
    if stale:
        sys.exit(f"out of date: {', '.join(stale)}. Run python tools/build_wiki_tables.py")
    print("up to date")


if __name__ == "__main__":
    main()
