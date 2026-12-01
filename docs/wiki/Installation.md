# Installation

OpenACMI needs no installer. You download a zip, unzip it, and run the program inside.

## Requirements

| | |
|---|---|
| System | Windows 10 or 11, 64-bit |
| Graphics | A GPU with DirectX 12 or Vulkan, and a current driver |
| Disk | About 35 MB for the program. Terrain and imagery you view are kept on disk and grow from there |
| Internet | Only for terrain, satellite imagery and the update check. Everything else works offline |

Linux and macOS are not packaged yet. You can try [building from source](Building-from-source).

## Install

1. Open the [latest release](https://github.com/Spearhead2/OpenACMI/releases/latest) and download `OpenACMI-vX.Y.Z-windows-x64.zip`.
2. Unzip it anywhere you can write to, such as your Documents folder or a games drive. Avoid `Program Files`: the built-in [updater](Updating) needs to write to the folder.
3. Run `OpenACMI.exe`.

Windows may warn that the program is from an unknown publisher. The executable is not code-signed. Choose **More info**, then **Run anyway**.

## What is in the folder

| | |
|---|---|
| `OpenACMI.exe` | The program |
| `assets` | Shapes, colours, the star catalogue, borders and the air-defence list. **It must stay beside the program** |
| `samples/demo.acmi` | A small recording to try things with |
| `README.md`, `CHANGELOG.md`, `LICENSE` | About the program, what changed, and the licence |

You can move or copy the whole folder. Your settings are not in it: they are kept per Windows user, so they follow you from one copy to another. See [Settings and cache files](Settings-and-cache-files).

## Check the download (optional)

Each release states the SHA-256 of its zip, in the release notes and next to the file on GitHub. To compare, in PowerShell:

```powershell
Get-FileHash .\OpenACMI-vX.Y.Z-windows-x64.zip -Algorithm SHA256
```

## Open recordings by double-click

1. Choose **File › Preferences…**
2. Under **File association** at the top, turn it on.

Files ending in `.acmi`, `.zip.acmi` and `.txt.acmi` then open in OpenACMI. This applies to your Windows user only.

If Windows keeps using another program you chose earlier, Preferences says so and offers **Open default apps settings**. You can also right-click a recording, choose **Open with › Choose another app**, pick OpenACMI and choose **Always**.

To undo it, use the same place in Preferences.

## Uninstall

1. If you turned on the file association, turn it off in Preferences.
2. Delete the program folder.
3. To remove every trace, also delete the settings and the tile cache: see [Settings and cache files](Settings-and-cache-files).

## Next

[Quick start](Quick-start) walks through the demo recording.
