# 3D models

OpenACMI ships with simple generic shapes: fixed-wing aircraft, helicopter, missile, bomb, vehicle, ship and so on. To see real aircraft models, point it at a folder of models of your own using the guidance below](#using-your-own-models).

## Using your own models

1. **Get a set of models** named the way Tacview names them, such as `FixedWing.F-16.glb` or `Vehicle.Tank.T-72.obj`. The usual source is the [Tacview community model library](https://github.com/Vyrtuoz/Tacview). It is licensed under the GPL v3 and is **not** part of OpenACMI; see that repository for its terms.
2. **Put them in a folder**, or in a folder named `meshes` or `meshesobj` inside one.
3. Choose **File › 3D Model Folder…** and pick that folder.

The change takes effect at once. The same menu entry tells you how many models were found and where. The folder can also be set under **General** in [Preferences](Preferences).

While no models of your own are found, the 3D view says so.

## Formats

| Format | Notes |
|---|---|
| `.glb` | Binary glTF. Loads fastest, and is used when both formats exist for a model |
| `.obj` | Wavefront OBJ |

Only the shape is read. Materials and textures are ignored. Normals are ignored and are calculated when a model is loaded into memory. Every object is drawn in its [side's colour](Colours-and-coalitions).

A model of yours with the same file name as a bundled shape replaces it.

## How a model is chosen

For each object, OpenACMI tries these in order and uses the first that finds a file:

1. **The object's `Shape` property**, if the recording or [Edit Object](Editing-and-saving#choosing-a-3d-model) gave it one. It names a model file directly.
2. **The object's name.** `F-16C` is looked up among the model files, ignoring case and treating spaces, underscores, slashes and dots as hyphens. Category prefixes such as `FixedWing.` or `Vehicle.Tank.` are tried according to the object's type, and looser spellings are tried after the exact one, so `F-16C_50` still finds `FixedWing.F-16.glb`.
3. **The object's type.** A generic shape for what kind of thing it is: a helicopter for `Rotorcraft`, a missile for `Missile`, a ship for `Sea`, and so on.

Shells, bullets, flares, chaff, shrapnel, explosions and beams have no model. They are drawn as points and trails.

## Seeing which model is used

The [Telemetry panel](Telemetry-panel) has a **3D model** row with the file each selected object is drawn with. `(generic)` after the name means a stand-in shape was used because nothing matched the object's name.

If an object gets the wrong model:

- rename or add a model file so that its name matches, or
- right-click the object, choose **Edit Object…** and pick a model by hand. **Browse…** there takes a model file from anywhere.

## Size

Models are drawn at real size close up. From far away they are enlarged so that they stay visible. The settings for this are under **Object size** in [Preferences](Preferences), with a **Model scale** for making everything larger or smaller.

## Other files in the folder

The model folder can also hold:

| File | |
|---|---|
| `acmi_colors.json` | Your own colour schemes. See [Colours and coalitions](Colours-and-coalitions) |
| `threats.toml` | Your own air-defence systems. See [Air Defence Database](Air-Defence-Database) |

## For developers

If no folder has been chosen, OpenACMI looks at the `OPENACMI_DATA_DIR` environment variable, then for a `data` folder beside the program. See [Command-line options](Command-line-options).
