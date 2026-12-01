# Command-line options

OpenACMI is normally started by double-click. From a terminal it takes a file to open and a few options.

```text
OpenACMI.exe [FILE.acmi] [options]
```

## Opening a file

```powershell
.\OpenACMI.exe C:\Recordings\sortie.zip.acmi
```

The file can be plain or zipped ACMI. This is also what Windows does when you double-click a recording that is associated with OpenACMI.

## Options

| Option | |
|---|---|
| `--associate` | Make `.acmi`, `.zip.acmi` and `.txt.acmi` files open with this copy of OpenACMI, for the current Windows user, then exit |
| `--remove-association` | Undo that, then exit |
| `-h`, `--help` | Print the usage and exit |

`--associate` and `--remove-association` do what the **File association** switch in [Preferences](Preferences#file-association) does. They exit with code 0 on success and 1 on failure, so they can be used from an install script.

The program also has options that exist only to help its development, such as taking a screenshot and exiting. They are not listed here and may change without notice.

## Environment variables

| Variable | |
|---|---|
| `OPENACMI_ASSETS` | Folder to use as the `assets` folder, in place of the one beside the program |
| `OPENACMI_DATA_DIR` | Folder to look in for your own models and colours, when none is chosen in the program. See [3D models](3D-models) |
| `RUST_LOG` | How much the program writes to the terminal: `error`, `warn`, `info` (the default) or `debug` |

## Seeing what the program is doing

Started from a terminal, OpenACMI prints a log: which files it loaded, how many models it found, and any problem it ran into. For more detail:

```powershell
$env:RUST_LOG = "debug"; .\OpenACMI.exe
```

Include that output when you [report a problem](Troubleshooting-and-FAQ#reporting-a-problem).
