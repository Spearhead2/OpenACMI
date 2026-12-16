# Falcon BMS steerpoints

OpenACMI can draw a Falcon BMS pilot's planned mission in the 3D view: the flight plan, target steerpoints, the lines drawn on the map and the preplanned threats. It reads them from the pilot's `callsign.ini`, the file BMS saves the data cartridge to.

They are drawn over whatever is loaded, so a recording of the flight can be compared with its plan. They also work with no recording open.

## Loading the file

The file is in the `User\Config` folder of your Falcon BMS installation, named after your callsign: `Viper.ini` for the callsign Viper.

1. **Drop the file onto the window**, or choose **File › Import Falcon BMS Steerpoints…** and pick it.
2. OpenACMI asks **What is this file?** Leave **Falcon BMS callsign.ini** chosen.
3. Check the **Theatre**. See [below](#the-theatre).
4. Click **Load**.

With no recording open, the view moves to the steerpoints. With one open, the view stays where it is.

Loading another file replaces the first. A file with no `[STPT]` section, or with nothing set in it, is refused with a message.

## What is drawn

| In the file | Drawn as |
|---|---|
| Steerpoints 1 to 24 that are part of the flight plan | A white circle with its number, joined in order by a solid white line |
| Other steerpoints that are set, such as targets | A white triangle with its number and name |
| Weapon targets | A white triangle labelled `W` and its number |
| Lines (the four drawn on the map display) | Dashed pale lines |
| Preplanned threats | A red cross with its name, and a red circle at the range set for it |

Everything stands on the ground, following the terrain. Steerpoints that were never set are left out.

## Showing and hiding

While a file is loaded, the View panel has a **Steerpoints & lines** switch. Hover it for the file and theatre it came from. **Remove** beside it forgets the file.

The steerpoints are not saved with the recording or in your settings: load the file again the next time you start OpenACMI.

## The theatre

The file gives each place as a distance north and east of a corner of the theatre's map, not as latitude and longitude. The same numbers are somewhere else in another theatre, so OpenACMI has to know which one the file was made for.

- **Dropped from inside the Falcon BMS folder**, the list offers every theatre installed there, read from the game's own files.
- **Copied elsewhere first**, the list offers only the two OpenACMI knows by itself: KTO (Korea) and ITO (Israel).

The theatre nearest to what the view is looking at is chosen to begin with. If the steerpoints appear in the wrong part of the world, load the file again with the right theatre.

## See also

- [Supported simulators](Supported-simulators#falcon-bms)
- [The 3D view](The-3D-view)
