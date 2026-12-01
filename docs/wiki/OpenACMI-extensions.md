# OpenACMI extensions

OpenACMI adds a small number of properties to the [ACMI file format](ACMI-file-format). They are not part of Tacview's specification.

Every extension follows the format's own rules: it is an ordinary `Name=Value` property. A program that does not know one will ignore it or carry it along as an unknown property, so a file that uses them is still a valid ACMI file.

## Summary

| Property | On | Value | Since |
|---|---|---|---|
| [`AirDefenceSystem`](#airdefencesystem) | an object | text | v0.4.2 |

## `AirDefenceSystem`

Says which air-defence system an object is, for [threat rings](Threat-rings) and [threat envelopes](Threat-envelopes), when its name alone would give the wrong answer or none.

| | |
|---|---|
| Applies to | Objects on the ground, ships and static objects, and anything tagged `AntiAircraft`. It is ignored on aircraft and weapons |
| Kind | Text, one value for the whole recording |
| Written by | *Edit Object*, when you choose something other than "Automatic", and then *File › Save As* |

### Values

| Value | Meaning |
|---|---|
| absent or empty | Automatic: the system is worked out from the object's `Name`, as described in [Air Defence Database](Air-Defence-Database) |
| the name of a system | That system, as it is named in the Air Defence Database, such as `SA-6 Gainful (2K12 Kub)`. Upper and lower case do not matter |
| `None` | Not an air defence. The object gets no rings, even if its name matches a system or the recording gives it an `EngagementRange` |

If the named system is not in the reader's database (it was removed, or the file came from someone with their own entries), OpenACMI falls back to the automatic match by name.

### Example

A truck that should be drawn as a Patriot battery, and a decoy that should not be treated as an SA-6:

```text
b7,T=1.2|0.4|610,Type=Ground+Vehicle,Name=M939,Coalition=Allies,AirDefenceSystem=MIM-104 Patriot
c2,T=1.05|0.5|555,Type=Ground+AntiAircraft,Name=SA-6,Coalition=Enemies,AirDefenceSystem=None
```

### Notes

- The property names a system, not its ranges. The ranges come from the reader's own database, so two people with different databases can see different rings for the same file.
- To give one object its own range without touching the database, the standard `EngagementRange` property does that and wins over the database figure.

## Rules for new extensions

When OpenACMI needs to store something the format has no property for:

1. Use an existing standard property if one fits.
2. Otherwise add one new property with a plain descriptive name in the format's style (`CamelCase`, no prefix).
3. It must be safe to ignore: a file has to read correctly in a program that has never heard of it.
4. An absent or empty value must mean "as if the property did not exist".
5. Document it on this page in the same change that adds it to the code.

## Not part of the recording

Some things that affect what you see are kept outside the ACMI file and are not extensions:

- The air-defence systems and their ranges: [Air Defence Database](Air-Defence-Database).
- Preferences and view options: [Preferences](Preferences).
- 3D models: [3D models](3D-models).
