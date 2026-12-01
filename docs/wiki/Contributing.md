# Contributing

Contributions of every kind are welcome: bug reports, recordings from simulators we have not tested, documentation, and code.

## Reporting a problem

Use the [issue tracker](https://github.com/Spearhead2/OpenACMI/issues). The most useful report has:

- the OpenACMI version, from **About › About OpenACMI…**;
- what you did, what you expected and what happened;
- **a recording that shows the problem**, or a part of one. This helps more than anything else;
- the simulator and exporter that made the recording.

See [Troubleshooting and FAQ](Troubleshooting-and-FAQ) first, in case it is a known matter.

## Suggesting a feature

Open an issue and describe what you want to do, not only how. The [Roadmap](Roadmap) lists what is already planned.

## Testing with your simulator

If you fly something other than DCS World or Falcon BMS, open one of your recordings and tell us what looks wrong: objects in the wrong place, missing models, air defences that are not recognised. See [Supported simulators](Supported-simulators).

## Improving the air-defence figures

The ranges in the [Air Defence Database](Air-Defence-Database) are approximate. If you have a public source for a better figure, or a system that is missing, open an issue or a pull request against `assets/threats.toml`. Say where the figure comes from.

## Documentation

This wiki's pages live in [`docs/wiki`](https://github.com/Spearhead2/OpenACMI/tree/main/docs/wiki) of the repository. To fix or add a page, change the file there and open a pull request. Edits made directly on the wiki are overwritten. See [Releasing](Releasing#this-wiki).

## Code

1. Read [Building from source](Building-from-source) and [Architecture](Architecture).
2. Make your change on a branch.
3. Before opening a pull request, run:

   ```bash
   cargo test --workspace
   ```

   ```bash
   cargo clippy --workspace --all-targets -- -D warnings
   ```

   CI runs the same two and fails on any warning.
4. Open a pull request that says what the change does and how you checked it.

### Conventions

- **Tests go with the code.** A fix comes with a test that fails without it, where that is practical.
- **Comments say why**, in plain sentences. Each source file opens with a paragraph on what it is for.
- **User-facing changes go in `CHANGELOG.md`**, under `Unreleased`, written for someone who uses the program.
- **A new property in the ACMI format** is documented on [OpenACMI extensions](OpenACMI-extensions) in the same change.
- **A new setting** gets a row in Preferences with a sentence of explanation.

## Licence

OpenACMI is under the MIT licence. By contributing you agree that your contribution is too.

Do not add 3D models, map data or other material unless its licence allows it to be redistributed under those terms. The models of real aircraft that many people use with OpenACMI are not part of the project for that reason: see [3D models](3D-models).
