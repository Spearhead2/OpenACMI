# Cameras and controls

## Cameras

OpenACMI has four cameras. Press `C` to step through them, or pick one under **Camera** in the View panel.

| Camera | What it does | Needs a primary object |
|---|---|---|
| **Global orbit** | Orbits the Earth. The view to start from, and the one for seeing a whole recording | no |
| **Tracking** | Orbits the primary object and follows it as it moves | yes |
| **Cockpit** | Sits in the primary object and looks where you point. Shows a [head-up display](Cockpit-view-and-HUD) | yes |
| **Free flight** | You fly the camera yourself | no |

Selecting an object while in Global orbit switches to Tracking, since picking something is usually a request to look at it.

With terrain on, the camera stays above the ground.

### Field of view

The **FOV** slider under the camera list sets the vertical field of view. A narrow angle acts as a telephoto lens.

## Mouse

| Input | Action |
|---|---|
| Left or right drag | Orbit (Global orbit, Tracking). Look around (Cockpit, Free flight) |
| Wheel | Zoom. In Free flight, change speed |
| Right button + wheel, in the Cockpit | Zoom in and out |
| Middle drag | Scrub through time |
| `Shift` + right drag | Move the sun |
| Click an object | Select it as primary |
| `Ctrl` or `Shift` + click an object | Select it as secondary |
| Right-click an object | Menu: edit the object, select it as primary or secondary |
| Click the globe | Show the coordinates under the pointer |
| Click or drag in a graph | Move playback to that moment |
| Click or drag on the timeline | Move playback to that moment |

In the Cockpit, the wheel alone does nothing, so that a stray scroll does not change your view. Hold the right button to zoom.

## Keyboard

| Key | Action |
|---|---|
| `W` `A` `S` `D`, arrow keys | Orbit, or fly in Free flight |
| `Q` `E` | Down and up, in Free flight |
| `Shift` | Faster |
| `+` `-` | Zoom |
| `Space` | Play or pause |
| `,` `.` | Previous or next recorded sample of the primary object |
| `Home` `End` | Start or end of the recording |
| `C` | Next camera |
| `Ctrl+O` | Open a recording |
| `Ctrl+S` | Save As |

## Speeds and distances

[Preferences](Preferences) has, under **Camera**: how fast the mouse and the keyboard orbit, how far from an object the Tracking camera starts, and the Free flight camera's starting speed.

## See also

- [Selecting objects](Selecting-objects)
- [Cockpit view and HUD](Cockpit-view-and-HUD)
- [Timeline and playback](Timeline-and-playback)
