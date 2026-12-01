# Building from source

You do not need to be a programmer to build OpenACMI. It takes three installs and two commands.

Most people do not need to build it at all: [Installation](Installation) covers the ready-made Windows release.

## 1. Install the tools

| What | Where | Notes |
|---|---|---|
| **Git** | [git-scm.com](https://git-scm.com/downloads) | Only used to download the source. You can instead use **Code › Download ZIP** on the GitHub page and unzip it |
| **Rust** | [rustup.rs](https://rustup.rs/) | Run the installer and accept the defaults. This gives you the `cargo` command |
| **C++ build tools** (Windows) | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) | The Rust installer offers to install these. If you do it yourself, tick **Desktop development with C++** |

Open a **new** terminal afterwards (PowerShell or Command Prompt on Windows), so that it knows about the freshly installed tools.

### Linux and macOS

Neither has been tried yet, so expect to adjust.

- **Linux:** in place of the Visual Studio tools you need a C compiler and the development packages for GTK 3, Wayland or X11, and xkbcommon. On Debian or Ubuntu that is roughly `sudo apt install build-essential pkg-config libgtk-3-dev libxkbcommon-dev libwayland-dev libx11-dev`.
- **macOS:** `xcode-select --install`.

## 2. Download and build

```bash
git clone https://github.com/Spearhead2/OpenACMI.git
```

```bash
cd OpenACMI
```

```bash
cargo build --release
```

The first build downloads and compiles everything OpenACMI depends on, and takes several minutes. Later builds take seconds.

The project names the Rust version it is built with in `rust-toolchain.toml`. `cargo` installs that version by itself the first time.

When it finishes, the program is at `target/release/openacmi.exe` (`target/release/openacmi` on Linux and macOS).

## 3. Run it

```bash
cargo run --release -- samples/demo.acmi
```

Or start `target/release/openacmi.exe` directly. Run from there, it finds the `assets` folder in the source tree by itself.

## Making a copy you can move or share

The program needs only the `assets` folder beside it.

1. Create a new folder, for example `OpenACMI`.
2. Copy `target/release/openacmi.exe` into it.
3. Copy the whole `assets` folder into it, so that you have `OpenACMI/assets/...`.

That folder can be zipped, moved or put on another computer. Settings are kept per user, not in the folder: see [Settings and cache files](Settings-and-cache-files).

On Windows, `tools/package.ps1` builds the same zip a release has. See [Releasing](Releasing).

## Updating your build

>IMPORTANT: A copy built from source does not use the built-in updater, you will need to rebuild the program yourself.

```bash
git pull
```

```bash
cargo build --release
```

## If something goes wrong

| Problem | Fix |
|---|---|
| `cargo` is not recognised | Open a new terminal after installing Rust, or sign out and in again |
| `link.exe` not found (Windows) | The C++ build tools are missing. Install them as in step 1 |
| A blank or black 3D view | Update your graphics driver. OpenACMI needs DirectX 12, Vulkan or Metal |
| Anything else | Open an [issue](https://github.com/Spearhead2/OpenACMI/issues) with the last lines the build printed |

## Next

- [Architecture](Architecture) for how the code is organised
- [Contributing](Contributing) for sending a change back
