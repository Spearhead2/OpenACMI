# Cockpit view and HUD

The Cockpit camera puts you inside the primary object, looking out, with a head-up display built from the recording's data.

## Entering the cockpit

1. Select an aircraft or a weapon as the [primary object](Selecting-objects).
2. Press `C` until the camera is **Cockpit**, or choose it under **Camera** in the View panel.

The object you sit in is not drawn, so that it does not block the view.

## Looking around

| Input | Action |
|---|---|
| Left or right mouse click + drag | Turn your head |
| Right mouse button + scroll wheel | Zoom in and out |
| **FOV** slider in the View panel | Field of view |

The wheel alone does nothing in the cockpit, so that a stray scroll does not move the view.

## The aircraft HUD

For an airplane or a helicopter the display imitates a fighter's HUD:

![Aircraft HUD](../aircraft-hud.png)

| Symbol | Shows |
|---|---|
| Pitch ladder | Pitch and roll against the real horizon |
| Flight path marker | Where the aircraft is actually going, as opposed to where its nose points |
| Heading scale | Heading |
| Speed tape, left | Airspeed |
| Altitude tape, right | Altitude |
| Target box | The secondary object, where it really is in your view |

The ladder, the flight path marker and the target box are placed over the things they stand for, as on a real HUD. The whole display is fixed to the aircraft: when you turn your head or zoom, it moves and scales as one piece.

A value OpenACMI had to estimate starts with **≈**, as in the [Telemetry panel](Telemetry-panel#estimated-values).

## The weapon HUD

A missile, bomb or rocket gets a simpler display, as a seeker's view:

![Aircraft HUD](../weapon-hud2.png)

| Symbol | Shows |
|---|---|
| Reticle | A large circle about the nose with an open crosshair |
| Flight path marker | Where the weapon is going |
| Left | Mach in the box, airspeed beneath it |
| Right | Altitude |
| Target box | The secondary object (if selected) |

Select the weapon as primary and its target as secondary to ride it to impact.

## Settings

- **HUD in cockpit view** in the View panel switches the display on and off.
- [Preferences](Preferences) has its colour and size under **Cockpit HUD**.

## See also

- [Cameras and controls](Cameras-and-controls)
