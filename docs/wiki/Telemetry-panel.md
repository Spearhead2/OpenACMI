# Telemetry panel

The Telemetry panels show everything the recording knows about a selected object at the time on screen. **Telemetry 1** is for the primary object and **Telemetry 2** for the secondary one.

Values follow the units chosen in the View panel: feet, knots and nautical miles, or metric.

## Sections

### Identity

| Row | |
|---|---|
| ID | The object's id in the recording, in hexadecimal |
| Name | What it is: the aircraft or unit type |
| Call sign, Pilot, Group | Who it is |
| Coalition, Country | Whose it is |
| Type | Its type tags, such as `Air+FixedWing` |
| 3D model | The model file it is drawn with. `(generic)` means a stand-in shape is used because no model of that type was found. See [3D models](3D-models) |

A dash means the recording does not say.

### Air defence

Shown for an object that is an air-defence unit:

| Row | |
|---|---|
| System | The system it was matched to, from the [Air Defence Database](Air-Defence-Database) |
| Engagement range | How far its weapons reach. `(recorded)` means the recording gave the figure itself |
| Detection range | How far its radar sees |
| Ceiling | The highest target it can reach |

A note reminds you that the ranges are approximate figures for that kind of system, unless the recording supplied them.

### Position

Latitude, longitude, altitude above sea level, and altitude above the ground. If the recording has no height above ground, OpenACMI works it out from the terrain under the object.

### Air defences in reach

Shown for aircraft and weapons while [threat rings](Threat-rings) are on and another side has air defences. It lists every site the object is within reach of right now, nearest danger first:

| Text | Meaning |
|---|---|
| in engagement range, **in red** | Inside the site's engagement ring, beyond its minimum range and under its ceiling |
| in detection range | Inside its detection ring only |
| above its ceiling | Inside the engagement ring, but too high for it |
| inside its minimum range | Inside the engagement ring, but too close for it |

Each line gives the distance to the site. "none" means no site reaches the object at this moment. See [Threat envelopes](Threat-envelopes) for what is and is not taken into account.

### Attitude

Heading, pitch, roll and angle of attack.

### Motion

Indicated, calibrated and true airspeed, ground speed, Mach, vertical speed, turn rate and G.

### Other properties

Every other property the recording carries for the object, such as fuel, throttle, landing gear or the locked target. See the [ACMI file format](ACMI-file-format) for what each means.

## Estimated values

Recordings often leave out airspeeds, Mach, G or angle of attack. Where one is missing, OpenACMI estimates it and marks it so that you can tell it from recorded data:

- The row is **amber**.
- The value starts with **≈**.
- Hovering the row says how the estimate was made.

A note under the section says the same. The estimates come from the flight path, assuming the standard atmosphere and no wind. Angle of attack also needs the recorded attitude. A recorded value is always used when there is one.

## An object that is not there

If the selected object does not exist at the time on screen, the panel shows its identity and "Not in the world at this time". The [timeline](Timeline-and-playback) shows when it does exist.

## Moving the panel

Like every panel, Telemetry can be docked to any side of the 3D view or floated as a window. Use the **…** button at the end of its tab row, or the **View** menu.

## See also

- [Graphs and Compare](Graphs-and-Compare) to see a value over time
- [Editing and saving](Editing-and-saving) to export an object's telemetry
