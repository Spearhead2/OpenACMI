# Threat envelopes

OpenACMI can tell you when the object you are following was within reach of another side's air defences, and by which system.

It applies to anything that flies: aircraft and weapons. It needs [threat rings](Threat-rings) to be switched on.

## Where it shows

### On the timeline

For the **primary** object, the [timeline](Timeline-and-playback#time-inside-threat-envelopes) carries two bands:


| Band | Meaning |
|---|---|
| Amber, along the bottom | Within detection range of at least one site |
| Red, taller | Within engagement range of at least one site |

![Threat envelopes in the timeline](../timeline_threat.png)
Hover a band to read when the stretch starts and ends. **In Threat Envelope (Timeline)** in the View panel switches the bands on and off.

### In the Telemetry panel

**Air defences in reach** lists each site the object is within reach of at the time on screen, with the distance to it. A site whose engagement range it is inside is shown **in red**. See [Telemetry panel](Telemetry-panel#air-defences-in-reach).

![Threat envelopes in the telemetry panel](../telemetry_threat.png)

## What "within range" means

For each site of another side, at each moment:

| | Rule |
|---|---|
| **Within detection range** | The distance over the ground from the site is no more than its detection range |
| **Within engagement range** | The distance over the ground is no more than its engagement range, **and** no less than its minimum range, **and** the object is no higher above the site than its ceiling |

So an aircraft directly over a launcher, inside its dead zone, or one flying above the system's ceiling, is not counted as within engagement range. The Telemetry panel says which: "inside its minimum range" or "above its ceiling".

Minimum range and ceiling come from the [Air Defence Database](Air-Defence-Database). A system that has neither figure is judged on distance alone.

## Whose sites count

- Sites of **another side** than the object's. A site of the same coalition is not a threat.
- If the object or the site has no side recorded, the site counts.
- A site the object itself belongs to never counts.
- A side whose rings you have hidden in the View panel is left out.

## What is not taken into account

- **Terrain.** A target hidden behind a ridge still counts as within range.
- **The radar horizon.** A low target far away still counts as detected.
- **The target.** Its size, speed, heading and countermeasures make no difference.
- **Whether the site is switched on, loaded, or looking that way.**
- **The accuracy of the ranges.** They are approximate public figures.

Read the bands as "geometrically inside the ring and under the ceiling", not as "was being shot at".

## How precise the times are

The object's path is checked at up to 3,000 moments across its life, no closer together than half a second. The start and end of a band are therefore accurate to about half the time between two checks: a fraction of a second for a missile, and around a second for an aircraft in an hour-long recording.

Sites are worked out anew at each of those moments, so a site stops counting once the recording removes it.

## See also

- [Threat rings](Threat-rings)
- [Air Defence Database](Air-Defence-Database)
