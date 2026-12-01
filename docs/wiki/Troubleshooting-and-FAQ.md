# Troubleshooting and FAQ

## Starting

### Windows says the program is from an unknown publisher

The executable is not code-signed. Choose **More info**, then **Run anyway**. You can check the download against the SHA-256 the release states: see [Installation](Installation#check-the-download-optional).

### The 3D view is blank or black

OpenACMI needs a GPU with DirectX 12 or Vulkan. Update your graphics driver. On a computer with two graphics cards, make sure OpenACMI runs on the more capable one.

### Shapes, borders or stars are missing

The `assets` folder must stay beside `OpenACMI.exe`. If you moved the program alone, move the folder with it.

## The globe

### The ground is blurry, or plain

Terrain and imagery download as you look at a place. Give it a few seconds. If it stays plain:

- Check your internet connection.
- In [Preferences](Preferences#terrain), check that **Download tiles** is on.
- In the View panel, check that **Ground** is not set to **World map (flat)**.

### Can I use it offline?

Yes. Places you have already viewed are kept on disk. Everything except terrain, imagery and the update check works without a connection. See [Settings and cache files](Settings-and-cache-files#working-offline).

### The tile cache is using a lot of disk space

Clear it under **Terrain** in Preferences. See [Settings and cache files](Settings-and-cache-files#the-tile-cache).

### It is night, and I cannot see anything

Turn off **Sun lighting** in the View panel to light everything fully, or raise **Night-side brightness** in Preferences.

## Objects

### Every aircraft is the same plain shape

OpenACMI ships with generic shapes only. See [3D models](3D-models) for how to add real ones.

### One object has the wrong model

Right-click it, choose **Edit Object…** and pick a model. See [3D models](3D-models#seeing-which-model-is-used).

### A SAM has no threat ring, or the wrong one

Its name is probably spelled in a way the database does not know. Either add the spelling to the system under **Data › Air Defence Database…**, or set the system for that object in **Edit Object…**. See [Air Defence Database](Air-Defence-Database#how-an-object-is-matched-to-a-system).

### The threat ranges look wrong

They are approximate public figures, not your simulator's. You can change any of them: see [Air Defence Database](Air-Defence-Database).

### A value is amber and starts with ≈

The recording does not contain it, so OpenACMI estimated it. See [Telemetry panel](Telemetry-panel#estimated-values).

### Small objects look huge from far away

Distant objects are enlarged so that they stay visible. Adjust or switch this off under **Object size** in [Preferences](Preferences#object-size).

## Recordings

### A recording will not open

OpenACMI reads ACMI 2.x, plain or zipped. If yours is one of those and still fails, please report it with the file attached.

### A recording opens but is empty for a long time at the start

Some recorders start their clock long before the flight. Drag the timeline to where the lit stretches and event ticks begin.

### A very large recording is slow or runs out of memory

Raise **Keep one frame in** under **General** in Preferences and open the file again. 2 keeps every second frame, and so on.

## Updating

### No update notice appears

The check runs when OpenACMI starts and needs internet. Use **About › About OpenACMI… › Check for Updates Now** to see the result, and check that **Check for updates at startup** is ticked.

### The update did not install

Nothing is changed when an update fails. The usual cause is a program folder OpenACMI cannot write to, such as one under `Program Files`. Move the folder, or update by hand: see [Updating](Updating#updating-by-hand).

## Reporting a problem

Open an issue at [github.com/Spearhead2/OpenACMI/issues](https://github.com/Spearhead2/OpenACMI/issues) with:

- the OpenACMI version, from **About › About OpenACMI…**;
- what you did, what you expected and what happened;
- the recording, or a part of it, if the problem is with a file;
- the program's log, if it crashes or misbehaves at start. See [Command-line options](Command-line-options#seeing-what-the-program-is-doing).
