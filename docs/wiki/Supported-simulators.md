# Supported simulators

OpenACMI opens any ACMI 2.x recording and connects to any server that speaks Tacview's real-time telemetry protocol. It does not matter which program produced the data.

| Simulator | How it produces ACMI |
|---|---|
| DCS World | The Tacview exporter for DCS (DCS2ACMI), which writes recordings and can serve real-time telemetry |
| Falcon BMS | Built-in ACMI recording |
| IL-2 Sturmovik | Built-in ACMI export |
| X-Plane | Tacview plugin |
| MSFS, FSX | Tacview plugin |
| Anything else | Any tool that writes ACMI 2.x text, or serves the real-time protocol |

Setting up the exporter is done in the simulator, following its own or Tacview's instructions. OpenACMI only needs the resulting `.acmi` or `.zip.acmi` file, or the address of the telemetry server.

## How recordings differ

The format leaves a lot to the recorder, and recorders use that freedom. These are the differences OpenACMI knows about and allows for.

### Falcon BMS

- **Time counted from midnight.** A BMS recording lists every object's starting state first and then counts time from midnight, so its first moment may be "34,000 seconds". OpenACMI treats the opening state as belonging to that first moment, so the recording starts where the flight does.
- **Air defences are not tagged.** BMS records a SAM launcher as an ordinary ground vehicle. OpenACMI therefore recognises air defences by name, not by type. See [Air Defence Database](Air-Defence-Database#how-an-object-is-matched-to-a-system).
- **Steerpoints come from the pilot's file.** The recording does not hold the flight plan. OpenACMI can draw it from the pilot's `callsign.ini`: see [Falcon BMS steerpoints](Falcon-BMS-steerpoints).
- **Batteries are many vehicles.** Each launcher and radar is its own object. OpenACMI groups them into [sites](Threat-rings#sites).

### DCS World

- **Real-time telemetry** is served on port `42674` by default. See [Real-time telemetry](Real-time-telemetry).

### All of them

- **Missing flight data.** Many recordings leave out airspeed, Mach, G or angle of attack. OpenACMI estimates what is missing and marks it. See [Telemetry panel](Telemetry-panel#estimated-values).
- **Events without a final separator**, object ids that are reused, and properties OpenACMI has never heard of are all accepted. See [ACMI file format](ACMI-file-format).
- **Names vary.** The same aircraft or SAM is spelled differently by different recorders. If an object gets the wrong 3D model or no threat ring, see [3D models](3D-models#seeing-which-model-is-used) and [Air Defence Database](Air-Defence-Database).

## If a recording does not load or looks wrong

Please [open an issue](https://github.com/Spearhead2/OpenACMI/issues) and attach the recording, or a part of it that shows the problem. A file that reproduces the problem helps more than anything else.

Say which simulator and exporter made it, and what you expected to see.

## Not supported

- ACMI 1.x, and other recording formats.
- Flat-world simulators whose maps are not a real place on Earth. Their recordings load, but objects are placed on the globe by their latitude and longitude, wherever that falls.
