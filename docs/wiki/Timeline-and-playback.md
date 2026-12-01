# Timeline and playback

The bar along the bottom of the window controls time.

## Transport

From left to right:

| Control | Action |
|---|---|
| ⏮ | Go to the start |
| ◀◀ | Slower |
| ▶ / ⏸ | Play or pause (`Space`). Pressing play at the very end starts again from the beginning |
| ▶▶ | Faster |
| ⏭ | Go to the end |
| Speed list | ×0.1, ×0.25, ×0.5, ×1, ×2, ×5, ×10, ×30 or ×60 |
| Clock | Time since the start, and the recording's length. Hover it for the date and time in UTC, when the recording has one |

Playback stops by itself at the end.

## The track

The wide bar is the whole recording, start on the left and end on the right.

- **Click or drag** anywhere on it to move to that moment.
- **The head** is the thin vertical line with a pointer on top. It marks the exact time being shown.
- **Hover** the track to read the time under the pointer and what the marks there mean.

Other ways to move in time:

| Input | Action |
|---|---|
| Middle drag in the 3D view | Scrub |
| `,` `.` | Previous or next recorded sample of the primary object |
| `Home` `End` | Start or end |
| Click or drag in a graph | Go to that moment |
| Click a line in the Event log | Go to that event |

## Marks on the track

### Events

Short ticks hanging from the top edge:

| Colour | Event |
|---|---|
| Red | An object was destroyed |
| Yellow | A bookmark in the recording |
| Blue | A take-off or landing |

The [Event log](Event-log-and-Session-panels) lists them all, with others that get no tick.

### When a selected object exists

Many objects are not in the world for the whole recording: a missile lives for a minute, an aircraft joins late or is shot down.

- The stretch of the recording the **primary** object exists for is lit.
- The **secondary** object's stretch is outlined with a thin frame.

Nothing is marked for an object that is there from start to end.

### Time inside threat envelopes

While the primary object is something that flies, the track shows when it was within reach of another side's air defences:

| Band | Meaning |
|---|---|
| Amber, along the bottom | Within detection range of a site |
| Red, taller | Within engagement range of a site |

Switch these with **In Threat Envelope (Timeline)** under **Threat rings** in the View panel. What counts as "within range" is explained on [Threat envelopes](Threat-envelopes).

## Live recordings

While a [real-time telemetry](Real-time-telemetry) stream is connected, a **● LIVE** button appears beside the clock. Lit, the view follows the newest data. Click on the track to look back in time, which pauses following; click the button to return to live.

## See also

- [Selecting objects](Selecting-objects)
- [Graphs and Compare](Graphs-and-Compare)
