# Air Defence Database

The Air Defence Database is the list of SAMs, anti-aircraft guns and radars that OpenACMI knows, with the ranges their [threat rings](Threat-rings) are drawn at. You can change any entry and add your own.

> **The figures are approximate.** They are round, publicly quoted maximum ranges for each family of system. They are not the performance of any particular variant and not what a simulator models. A real engagement envelope depends on the target's altitude, speed, heading and size, and on the terrain. If you know better figures for your simulator, put them in.

## The window

Choose **Data › Air Defence Database…**

- The **list** on the left has every system. Type in **Search** to narrow it by name or by any of the names it matches.
- The **form** on the right shows the system you picked.

| Mark in the list | Meaning |
|---|---|
| no mark | Came with OpenACMI, unchanged |
| (changed) | Came with OpenACMI, and you changed it |
| (yours) | You added it |

### The form

| Field | |
|---|---|
| Name | Shown in the Telemetry panel. The name of a system that came with OpenACMI cannot be changed |
| Names to match | What to look for in an object's name, separated by commas |
| Engagement range | How far its weapons reach. Untick for a radar on its own |
| Detection range | How far its radar sees. Untick for a system without one |
| Minimum range | Dead zone around the launcher. Optional |
| Ceiling | Highest target it can reach, above the site. Optional |

Changes apply to the rings at once and are saved straight away. A system needs a name and at least one of the two ranges before it is saved.

### Adding, deleting and resetting

| Button | |
|---|---|
| **New** | Adds a system of your own, ready to fill in |
| **Delete** | Removes a system you added |
| **Reset to original** | Discards your changes to a system that came with OpenACMI |

The list that ships with OpenACMI is never altered. A change to one of its entries is kept as your version of it, which is why it can always be reset.

## How an object is matched to a system

OpenACMI looks for a system's names in each object's `Name`.

- **Case, spaces and hyphens do not matter.** `SA-6` finds `sa6`, `SA 6` and `SA-6 Kub STR`.
- **Whole words only.** `SA-1` is not found in `SA-10`, and `Hawk` is not found in `Blackhawk`.
- **The longest match wins**, and between equals the one that comes first in the object's name. `SA-17 Buk-M2 (9K37M2)` is an SA-17, not an SA-11.
- **Between otherwise equal matches, your entries win.**
- **Only objects on the surface are considered**: ground units, ships and static objects. An F-4 Phantom is not a ZSU-23-4 because a name happens to match.

When a match is wrong or missing, you can either add the missing name to the system's **Names to match**, which fixes it for every recording, or set the system for that one object in [Edit Object](Editing-and-saving#choosing-an-air-defence-system).

If a recording gives an object its own `EngagementRange`, that figure is used in place of the database's.

## The file

Your changes and additions are kept in a file named `threats.toml` beside your settings file. The window shows its full path at the bottom. See [Settings and cache files](Settings-and-cache-files).

You can also edit the file by hand, or share it. It is read from two places:

1. beside your settings file, and
2. in your [3D model folder](3D-models).

Each system is a block like this:

```toml
[[system]]
name = "SA-6 Gainful (2K12 Kub)"
match = ["SA-6", "2K12", "Kub", "Gainful", "Straight Flush"]
engagement_km = 24
detection_km = 75
min_engagement_km = 4
max_altitude_m = 14000
```

| Key | |
|---|---|
| `name` | Shown in the Telemetry panel. An entry with the same name as a shipped one replaces it |
| `match` | Names to look for in an object's name |
| `engagement_km` | Engagement range, in kilometres. Leave out for a radar on its own |
| `detection_km` | Detection range, in kilometres. Leave out for a system without a radar |
| `min_engagement_km` | Minimum range, in kilometres. Optional |
| `max_altitude_m` | Ceiling, in metres. Optional |

The shipped list is `assets/threats.toml` in the program folder. Do not edit that one: an update replaces it.

## Systems that ship with OpenACMI

<!-- generated:systems -->
50 systems. Ranges are in kilometres and the ceiling in metres; an empty cell means the system has no such figure.

| System | Engagement | Detection | Minimum | Ceiling | Names matched |
|---|---|---|---|---|---|
| SA-2 Guideline (S-75) | 45 | 145 | 7 | 25000 | SA-2, S-75, Guideline, Fan Song, HQ-2 |
| SA-3 Goa (S-125) | 25 | 80 | 3.5 | 18000 | SA-3, S-125, Goa, Low Blow, Neva, Pechora |
| SA-5 Gammon (S-200) | 240 | 320 | 17 | 35000 | SA-5, S-200, Gammon, Square Pair |
| SA-6 Gainful (2K12 Kub) | 24 | 75 | 4 | 14000 | SA-6, 2K12, Kub, Gainful, Straight Flush |
| SA-10 Grumble (S-300PS) | 90 | 200 | 5 | 27000 | SA-10, S-300, Grumble, Flap Lid, Big Bird, Clam Shell |
| SA-11 Gadfly (9K37 Buk) | 35 | 100 | 3 | 22000 | SA-11, 9K37, Buk, Gadfly |
| SA-12 Gladiator (S-300V) | 100 | 250 | 6 | 30000 | SA-12, S-300V, Gladiator, Giant |
| SA-17 Grizzly (Buk-M2) | 45 | 120 | 3 | 25000 | SA-17, Buk-M2, Buk M2, 9K37M2, 9K317, Grizzly |
| SA-20 Gargoyle (S-300PMU) | 195 | 300 | 5 | 27000 | SA-20, S-300PMU, Gargoyle, Tomb Stone |
| SA-21 Growler (S-400) | 250 | 400 | 5 | 30000 | SA-21, S-400, Growler, Triumf, Grave Stone |
| SA-8 Gecko (9K33 Osa) | 10 | 30 | 1.5 | 5000 | SA-8, 9K33, Osa, Gecko |
| SA-9 Gaskin (Strela-1) | 4.2 |  | 0.8 | 3500 | SA-9, Strela-1, Strela 1, 9K31, Gaskin |
| SA-13 Gopher (Strela-10) | 5 |  | 0.8 | 3500 | SA-13, Strela-10, Strela 10, 9K35, Gopher |
| SA-15 Gauntlet (9K330 Tor) | 12 | 25 | 1 | 6000 | SA-15, 9K330, 9K331, Tor, Gauntlet |
| SA-19 Grison (2K22 Tunguska) | 8 | 18 | 0.2 | 3500 | SA-19, 2K22, 2S6, Tunguska, Grison |
| SA-22 Greyhound (Pantsir-S1) | 20 | 36 | 1.2 | 15000 | SA-22, Pantsir, Pantsyr, 96K6, Greyhound |
| MIM-104 Patriot | 160 | 170 | 3 | 24000 | Patriot, MIM-104, MIM104 |
| MIM-23 Hawk | 45 | 100 | 1.5 | 18000 | Hawk, MIM-23, MIM23 |
| NASAMS | 30 | 120 | 1 | 15000 | NASAMS |
| Roland | 8 | 16 | 0.5 | 5500 | Roland |
| Rapier | 8 | 15 | 0.5 | 3000 | Rapier |
| Crotale | 11 | 20 | 0.5 | 6000 | Crotale |
| MIM-72 Chaparral | 9 |  | 0.5 | 4000 | Chaparral, MIM-72, M48 |
| AN/TWQ-1 Avenger | 8 |  | 0.2 | 3800 | Avenger, M1097 |
| HQ-7 | 12 | 25 | 0.5 | 6000 | HQ-7, FM-80, FM-90 |
| HQ-9 | 125 | 200 | 6 | 27000 | HQ-9 |
| SA-7 Grail (Strela-2) | 4.2 |  | 0.8 | 2300 | SA-7, Strela-2, Strela 2, 9K32, Grail |
| SA-14 Gremlin (Strela-3) | 4.5 |  | 0.5 | 3000 | SA-14, Strela-3, Strela 3, 9K34, Gremlin |
| SA-16 Gimlet (Igla-1) | 5 |  | 0.5 | 3500 | SA-16, Igla-1, 9K310, Gimlet |
| SA-18 Grouse (Igla) | 5.2 |  | 0.5 | 3500 | SA-18, Igla, 9K38, Grouse |
| SA-24 Grinch (Igla-S) | 6 |  | 0.5 | 3500 | SA-24, Igla-S, Igla S, 9K338, Grinch |
| FIM-92 Stinger | 4.8 |  | 0.2 | 3800 | Stinger, FIM-92, FIM92 |
| ZSU-23-4 Shilka | 2.5 | 20 |  | 1500 | ZSU-23-4, ZSU-23, Shilka |
| Flakpanzer Gepard | 4 | 15 |  | 3000 | Gepard |
| M163 Vulcan | 2 |  |  | 1200 | M163, Vulcan, VADS |
| KS-19 100 mm | 15 |  |  | 12700 | KS-19 |
| S-60 57 mm | 6 |  |  | 4000 | S-60, AZP S-60 |
| ZU-23-2 | 2.5 |  |  | 1500 | ZU-23 |
| ZPU 14.5 mm | 1.4 |  |  | 1400 | ZPU-2, ZPU-4, ZPU |
| P-12 Spoon Rest |  | 200 |  |  | P-12, P-18, Spoon Rest |
| P-14 Tall King |  | 400 |  |  | P-14, Tall King |
| P-19 Flat Face |  | 160 |  |  | P-19, P-15, Flat Face |
| P-37 Bar Lock |  | 250 |  |  | P-37, P-35, Bar Lock |
| P-40 Long Track |  | 175 |  |  | P-40, Long Track |
| 9S18 Snow Drift |  | 100 |  |  | Snow Drift, 9S18 |
| 1L13 Nebo |  | 300 |  |  | 1L13, Nebo |
| 55G6 Nebo-U |  | 400 |  |  | 55G6 |
| SON-9 Fire Can |  | 55 |  |  | Fire Can, SON-9 |
| AN/FPS-117 |  | 460 |  |  | FPS-117, AN/FPS-117 |
| AN/TPS-43 |  | 400 |  |  | TPS-43, AN/TPS-43 |
<!-- /generated:systems -->

## See also

- [Threat rings](Threat-rings)
- [Threat envelopes](Threat-envelopes)
- [OpenACMI extensions](OpenACMI-extensions) for how a hand-picked system is stored in a recording
