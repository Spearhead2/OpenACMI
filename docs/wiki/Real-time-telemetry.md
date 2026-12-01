# Real-time telemetry

OpenACMI can show a flight while it is happening. It connects to any server that speaks Tacview's real-time telemetry protocol, such as the Tacview exporter of DCS World, and draws the data as it arrives.

## Connecting

1. Choose **Real-Time Telemetry › Connect to Data Stream…**
2. Fill in:

   | Field | |
   |---|---|
   | Host | Address of the computer running the simulator. `127.0.0.1` is this computer |
   | Port | `42674` unless the server was set up differently |
   | Client name | The name the server sees you as |
   | Password | Only if the server asks for one |
   | Clear current session on connect | On: start with an empty recording. Off: add the stream to the recording that is open |

3. Choose **Connect**.

The window shows what is happening:

| Status | Meaning |
|---|---|
| Idle | Not connected |
| Connecting… | Reaching the host |
| Handshaking… | The host answered; the two are introducing themselves |
| Streaming from *name* | Data is arriving. The count of kilobytes received goes up |
| Retrying: *reason* | The connection failed or dropped. OpenACMI tries again every few seconds until you disconnect |

**Real-Time Telemetry › Disconnect** ends the stream. The data received so far stays open.

## Watching live

While connected, a **● LIVE** button sits beside the clock on the [timeline](Timeline-and-playback).

- Lit green, the view follows the newest data.
- Click or drag on the timeline to look back at something that already happened. The button turns to **⏸ PAUSED**. Data keeps arriving in the background.
- Click the button to jump back to live.

Everything else works as with a file: select objects, change camera, open graphs.

## Keeping what you saw

A live session is a recording like any other. **File › Save As…** writes everything received so far to an `.acmi` file. You can save while still connected.

## Troubleshooting

| Problem | Try |
|---|---|
| It stays on "Connecting…" or keeps retrying | Check the host and port. Make sure the simulator is running a mission with its telemetry server on, and that a firewall is not blocking the port |
| It connects, then retries straight away | A wrong password. The server does not say so: it just closes the connection |
| Connected, but nothing appears | The mission may be paused, or not started |
| Objects from an earlier flight are still there | Tick **Clear current session on connect** before connecting |

## For developers

The stream is ordinary ACMI text after a short handshake. See [ACMI file format](ACMI-file-format#real-time-telemetry).

## See also

- [Supported simulators](Supported-simulators)
