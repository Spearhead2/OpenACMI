# Colours and coalitions

## How an object gets its colour

Every object in a recording can carry a `Color` property, such as `Red` or `Blue`. OpenACMI looks that name up in its list of colour schemes and draws the object, its trail and its label in that scheme.

| Scheme |
|---|
| Black, White, Blue, Red, Green, Yellow, Orange, Violet |

Two exceptions:

- Shells, flares and chaff are always drawn in gold.
- An object with no `Color`, or with one OpenACMI has no scheme for, is drawn in slate grey.

## Colour and side

`Color` and `Coalition` are separate properties. Most simulators set both, so that one side is red and the other blue, but nothing forces them to agree.

Where OpenACMI needs to know which **side** an object is on, as for [threat rings](Threat-rings) and [threat envelopes](Threat-envelopes), it uses the `Coalition`, and falls back to the `Color` only when the recording gives no coalition.

## Changing an object's colour

Right-click the object, choose **Edit Object…** and set **Color**. The arrow beside the box lists the schemes with a swatch of each. See [Editing and saving](Editing-and-saving).

## Your own colour schemes

Put a file named `acmi_colors.json` in your [3D model folder](3D-models). Its entries are added to the built-in ones, and an entry with the same name as a built-in scheme replaces it.

Each scheme is an entry like this:

```json
{
  "Blue": {
    "name": "Blue",
    "display_color": "#3b90ff",
    "trail_color_main": "#3b90ff",
    "trail_color_tails": "#3b90ff00",
    "label_text": "#3b90ff",
    "label_border": "#3b90ff",
    "label_line": "#3b90ff",
    "label_background": "#ffffff"
  }
}
```

| Key | Colours |
|---|---|
| `display_color` | The 3D model |
| `trail_color_main` | The trail next to the object |
| `trail_color_tails` | The far end of the trail. The last two digits are opacity, so `00` fades the trail out |
| `label_text`, `label_border`, `label_line`, `label_background` | The parts of the name tag |

Colours are written as `#rrggbb`, or `#rrggbbaa` with opacity.

To use a new scheme, a recording has to name it in an object's `Color`, or you can set it with Edit Object.

## Other colours

These are in [Preferences](Preferences):

| Colour | Section |
|---|---|
| The background of space | General |
| The cockpit HUD | Cockpit HUD |
| The line between the primary and secondary object | Objects and labels |
| The grid and country borders | Grid and borders |
