# Selecting objects

OpenACMI lets you select two objects at a time: a **primary** and a **secondary**.

| | Primary | Secondary |
|---|---|---|
| Camera | Tracking and Cockpit follow it | |
| Telemetry | Telemetry 1 | Telemetry 2 |
| Graph | Graph 1 | Graph 2 |
| Compare panel | plotted in blue | plotted in orange |
| Timeline | its stretch is lit, and its time inside threat envelopes is shown | its stretch is framed |
| Cockpit HUD | the aircraft you sit in | boxed as the target |
| Export Telemetry (CSV) | the object exported | |

## How to select

### In the 3D view

| Input | Action |
|---|---|
| Click an object | Primary |
| `Ctrl` or `Shift` + click | Secondary |
| Right-click an object | A menu with **Select as Primary**, **Select as Secondary** and **Edit Object…** |

The object under the pointer is highlighted: it is drawn brighter and a little larger. If it belongs to an air-defence site, that site's [threat rings](Threat-rings) light up too.

### In the track selector

The bar above the 3D view has a **Primary** list and a **Secondary** list of every object in the recording. Type in a list to filter it. The ⇄ button between them swaps the two.

If the bar is hidden, turn it on with **View › Primary / Secondary Track Selection**.

## The line between them

A turquoise line joins the primary and the secondary object. It is drawn only while both are in the world at the time shown, so it disappears when a missile is gone or before an aircraft appears.

Its colour is under **Objects and labels** in [Preferences](Preferences).

## What the secondary object is for

Selecting a second object measures one against the other:

- The [Compare panel](Graphs-and-Compare) plots distance, closure rate, bearing to target and altitude difference.
- In the Cockpit, the [HUD](Cockpit-view-and-HUD) draws a box around it.

A typical pair is a shooter and its target, or a missile and the aircraft it is chasing.

## Objects that are not there

If you move to a time when a selected object does not exist, its Telemetry panel says "Not in the world at this time". The [timeline](Timeline-and-playback) shows where it does exist.

## See also

- [Telemetry panel](Telemetry-panel)
- [Editing and saving](Editing-and-saving)
