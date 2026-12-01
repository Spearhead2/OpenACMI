# Updating

OpenACMI can update itself. When a newer release is out, a notice appears in the corner of the 3D view and one click installs it.

## The update notice

When OpenACMI starts, it asks GitHub for the latest release. If that release is newer than yours, the notice says "OpenACMI X.Y.Z is available" and offers:

| Button | What it does |
|---|---|
| **Update** | Downloads and installs the release. You choose when to restart |
| **Release notes** | Opens the release's page in your browser |
| **Dismiss** | Hides the notice until the next time OpenACMI starts |

## Installing an update

1. Choose **Update**. The notice shows the download's progress, and you can keep working.
2. When it says "OpenACMI X.Y.Z is installed", choose **Restart now**, or carry on. The new version runs the next time you open OpenACMI.

If the update cannot be installed, the notice says so and nothing is changed. Use **Open release page** and install it yourself as described under [Updating by hand](#updating-by-hand).

## What an update changes

- It replaces the program and the files in `assets` that came with it.
- It leaves your settings, your own 3D models, your air-defence entries and the tile cache alone.
- It does not touch files in the folder that are not part of a release.
- A few shapes that earlier versions shipped and later ones withdrew are deleted from the `assets/meshes` folder the first time the new version starts.

## Safety

Nothing is installed without your click, and only when all of this is true:

- The download comes from this project's release page on GitHub.
- The download's SHA-256 matches the one the release states.
- Every file in it unpacks inside the program folder.
- The program is running from an unzipped release that it can write to.

Otherwise OpenACMI points you to the release page instead.

## Checking by hand

**About › About OpenACMI…** shows your version and has **Check for Updates Now**. A check started this way always tells you the result, including "OpenACMI is up to date".

## Switching the check off

In **About › About OpenACMI…**, untick **Check for updates at startup**. OpenACMI then contacts GitHub only when you choose **Check for Updates Now**.

The check sends nothing about you or your recordings. It reads the public description of the latest release.

## Updating by hand

1. Download the new zip from the [releases page](https://github.com/Spearhead2/OpenACMI/releases/latest).
2. Close OpenACMI.
3. Unzip it over your existing folder, or into a new folder and delete the old one.

Your settings carry over either way.

## Built from source?

A copy you built yourself is not updated this way. See [Building from source](Building-from-source).
