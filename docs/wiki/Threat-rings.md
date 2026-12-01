# Threat rings

Threat rings show how far each air-defence site in a recording can shoot and how far it can see, drawn in 3D around the site.

> **The ranges are approximate.** They are round public figures for each kind of system, not the performance of a particular variant and not what a simulator models. A ring is a rule of thumb, not a guarantee of safety. See [Air Defence Database](Air-Defence-Database).

## Which objects get rings

An object gets rings when:

- it is on the ground, a ship or a static object (aircraft and missiles never do, even when they share a name), and
- its name matches a system in the [Air Defence Database](Air-Defence-Database), or the recording itself gives it an `EngagementRange`.

You can also set or remove an object's system by hand: see [Editing and saving](Editing-and-saving#choosing-an-air-defence-system).

## Two ranges

| Range | Meaning | Drawn as |
|---|---|---|
| **Engagement** | How far the site's weapons reach | A tall, solid wall |
| **Detection** | How far its radar sees | A low fence of fine dashes, paler than the site's colour |

Rings are in the colour of the site's side.

A system without a radar of its own, such as a shoulder-launched missile, has only an engagement ring. A radar on its own has only a detection ring.

## Three ways to draw them

| Style | What you get |
|---|---|
| **Wall** | Upright walls only. They stand out from any angle |
| **Circle on the ground** | Circles laid on the terrain: a solid line for engagement, a dashed one for detection |
| **Wall and circle** | Both |

The engagement wall leans inwards towards its top and fades out at its top and bottom. It follows the terrain at its foot and is level above. Its height grows with its radius and is not the system's ceiling.

The detection fence stands on the ground and fades out upwards.

## Sites

Recordings list every vehicle of a battery separately: launchers, radars, command posts. Drawing a ring for each would bury the picture, so OpenACMI groups them:

- Units of the **same system and side within 6 km** of each other are one **site**, with one pair of rings centred between them.
- With **Merge nearby sites** on, sites of one side within 15 km of each other share a single detection ring, at the furthest range among them. This is what you want for a SAM battery with its search radar parked beside it.

A site only exists while its units do. Rings disappear when the recording removes the last unit of a site.

## Controls

Under **Threat rings** in the View panel:

| Control | |
|---|---|
| Threat rings | Everything on or off |
| Detection & Engagement / Engagement range / Detection range | Which rings to draw |
| Wall and circle / Wall / Circle on the ground | How to draw them |
| Merge nearby sites | As described above |
| In Threat Envelope (Timeline) | Mark on the timeline when the primary object is within reach. See [Threat envelopes](Threat-envelopes) |
| One tick box per side | Hide the rings of a side |

And under **Threat rings** in [Preferences](Preferences):

| Setting | |
|---|---|
| Opacity | How solid the rings are |
| Selected objects only | Draw rings only for the sites of the primary and secondary objects |

## Pointing at a site

Move the pointer over a unit of a site and its rings light up: whiter, more solid, and with a thicker circle. This shows which ring belongs to which site when several overlap.

The [Telemetry panel](Telemetry-panel#air-defence) of a selected unit shows its system, ranges and ceiling.

## What the rings do not show

- **Ceiling and minimum range.** The wall's height is for visibility only.
- **Terrain.** A ring is a circle, even where hills would hide a target from the radar.
- **Altitude.** Real reach shrinks against low and against very high targets.

These limits apply to the rings as drawn. The readout of whether an aircraft is inside an envelope does account for ceiling and minimum range: see [Threat envelopes](Threat-envelopes).

## See also

- [Air Defence Database](Air-Defence-Database)
- [Threat envelopes](Threat-envelopes)
