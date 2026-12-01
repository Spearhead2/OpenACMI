# Editing and saving

You can correct what a recording says about an object, save the result, and export an object's numbers.

## Edit Object

Right-click an object in the 3D view and choose **Edit Object…**

| Field | What it changes |
|---|---|
| Name | What the object is: the aircraft or unit type, such as `F-16C`. This also picks its 3D model and its air-defence system when those are left on automatic |
| Call sign, Pilot, Group | Who it is |
| Coalition | The side it is on |
| Country | Two-letter country code, such as `us` |
| Type | Its type tags joined by `+`, such as `Air+FixedWing`. See [Object types](ACMI-file-format#object-types) |
| Color | The colour scheme it is drawn in. The arrow beside the box lists the schemes |
| 3D model | The model file it is drawn with |
| Air defence | The air-defence system it is. Only shown for ground units, ships and static objects |

**Apply** makes the changes and keeps the window open. **OK** makes them and closes it. **Cancel** closes it without changing anything.

An edit replaces the value for the whole recording, not only from the current time, and takes effect at once.

### Choosing a 3D model

The **3D model** list has every model OpenACMI has found, with a filter box.

- **Automatic (by name and type)** lets OpenACMI choose, as it does for every object you have not edited.
- **Browse…** uses a `.glb` or `.obj` file from anywhere on your computer.

Under the fields, a line says which file the object would be drawn with. More on [3D models](3D-models).

### Choosing an air-defence system

The **Air defence** list decides which system's [threat rings](Threat-rings) the object gets:

| Choice | Result |
|---|---|
| Automatic (by name) | The system is worked out from the object's name. The list shows which one that is, or "none" |
| None (no threat rings) | The object is not an air defence, whatever its name says |
| A system from the list | That system, from the [Air Defence Database](Air-Defence-Database) |

Use it when a recording names a launcher in a way OpenACMI does not recognise, or when a decoy carries a real system's name.

## Save As

**File › Save As…** (`Ctrl+S`) writes the recording, with your edits, to a new file. You can choose:

| Format | |
|---|---|
| Compressed ACMI (`.zip.acmi`) | Smaller. The usual choice |
| ACMI text (`.acmi`) | Plain text you can read in an editor |

Everything in the recording is written back, including properties OpenACMI has no use for, so nothing is lost by opening and saving a file. Your edits are stored as ordinary properties; the air-defence choice uses a property of OpenACMI's own, described on [OpenACMI extensions](OpenACMI-extensions).

The original file is never changed unless you save over it.

## Export telemetry

**File › Export Telemetry (CSV)…** writes the primary object's data to a spreadsheet file. Select a primary object first.

The file has one row for each recorded position, with these columns:

| Column | |
|---|---|
| Time | Seconds from the recording's start reference |
| UTC | Date and time, for a recording that has a date |
| Longitude, Latitude | Degrees |
| Altitude | Metres above sea level |
| Roll, Pitch, Heading | Degrees |
| one per recorded numeric property | Such as `IAS`, `Mach` or `FuelWeight`, in the units of the [file format](ACMI-file-format#object-properties) |

The export holds what the recording contains. Values that OpenACMI estimates for display are not included.

## See also

- [Selecting objects](Selecting-objects)
- [Colours and coalitions](Colours-and-coalitions)
