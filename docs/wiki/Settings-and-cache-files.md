# Settings and cache files

OpenACMI keeps nothing of yours in its program folder. Your settings and the downloaded map tiles live in your Windows user profile, so they survive updates and are shared by every copy of OpenACMI you run.

## Where things are

| What | Where on Windows |
|---|---|
| Settings | `%APPDATA%\OpenACMI\config\settings.toml` |
| Your air-defence systems | `%APPDATA%\OpenACMI\config\threats.toml` |
| Window and panel layout | `%APPDATA%\OpenACMI\data\app.ron` |
| Terrain tiles | `%LOCALAPPDATA%\OpenACMI\cache\terrain` |
| Imagery tiles | `%LOCALAPPDATA%\OpenACMI\cache\imagery` |

Paste a path into the address bar of File Explorer to go there.

Your own 3D models and colour schemes are wherever you put them: see [3D models](3D-models).

## Settings

`settings.toml` holds everything in [Preferences](Preferences) and the View panel. It is written when OpenACMI closes.

It is a text file and can be edited by hand while OpenACMI is not running. Normally there is no need: every setting has a control in the program. A setting the file leaves out takes its default, and a file that cannot be read is ignored in favour of the defaults.

### Starting afresh

- **One section:** each section of Preferences has a **Reset to defaults** button.
- **Everything:** close OpenACMI and delete `settings.toml`.
- **The window layout only:** use **View › Reset Panel Layout**, or close OpenACMI and delete `app.ron`.

## The tile cache

Terrain and satellite imagery are downloaded the first time you look at a place and kept on disk. An area you have viewed then works offline, and loads at once.

The cache is never emptied automatically, so it grows as you look at new places.

### Seeing its size and clearing it

In **File › Preferences…**, under **Terrain**, the **Downloaded tiles** row shows how much disk space the tiles take and how many there are.

| Button | |
|---|---|
| **Refresh** | Measures the cache again |
| **Clear…** | Deletes every downloaded tile, after asking. They are downloaded again as needed |

Clearing removes only tile files. Anything else that happens to be in the folder is left alone.

### Moving it

**Cache folder** in the same section puts the cache somewhere else, such as a larger drive. Leave it empty for the usual place.

### Working offline

**Download tiles** in the same section, switched off, makes OpenACMI use only what is already cached. Places you have not viewed are then drawn without detail.

Choosing **World map (flat)** as the ground in the View panel needs no tiles at all.

## Your air-defence systems

Changes you make under **Data › Air Defence Database…** are written to `threats.toml` as you make them. The file can be copied to another computer or shared. See [Air Defence Database](Air-Defence-Database#the-file).

## What an update touches

An update replaces the program folder's own files and nothing listed on this page. See [Updating](Updating).

## Removing everything

To leave no trace of OpenACMI: turn off the file association in Preferences, then delete the program folder, `%APPDATA%\OpenACMI` and `%LOCALAPPDATA%\OpenACMI`.
