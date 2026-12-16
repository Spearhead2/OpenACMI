# The 3D view

The 3D view is the real Earth at real size, with the recording's objects where they were. It is accurate at any scale, from orbit down to a few metres from an aircraft.

What it shows is set in the **View** panel. If the panel is closed, open it from **View** in the menu bar.

## The ground

The **Ground** list in the View panel chooses what the globe is drawn with:

| Choice | What you get |
|---|---|
| Satellite imagery | Cloud-free satellite pictures draped over 3D terrain, at about 10 m per pixel |
| Elevation: Natural | 3D terrain coloured by height: green lowlands through tan and rock to snow |
| Elevation: Atlas | The tints of a printed atlas |
| Elevation: Arid | Sand and rock |
| Elevation: Greyscale | Height as shades of grey |
| Elevation: Dark | Dim colours, so that objects stand out |
| World map (flat) | A flat picture of the world with no terrain. Needs no internet |

Terrain and imagery are downloaded the first time you look at a place and kept on disk afterwards, so an area you have viewed works offline. The ground sharpens as tiles arrive. See [Settings and cache files](Settings-and-cache-files) for where they are kept and how to clear them.

### Land and water

- Water is blue and darkens with depth. The sea floor has its real shape.
- Land below sea level, such as the Dead Sea shore or Death Valley, is drawn as land at its true height.
- Lakes above sea level, such as the Great Lakes, are drawn as water.

### Clicking the ground

Click the globe to see the coordinates under the pointer, and the terrain height there.

## The sky

| Switch | What it shows |
|---|---|
| Atmosphere | The sky, haze with distance, the blue rim of the planet, and red light near sunrise and sunset |
| Stars | The roughly 9,000 stars visible to the naked eye, in their true places for the recording's date and time. They fade at dusk and dawn |
| Sun lighting | Lights the globe and objects from the sun. Off shows everything fully lit |
| Sun at recorded time | Puts the sun where it really was at the recording's date and time. Needs a recording that has a date |

To move the sun yourself, hold `Shift` and drag with the right mouse button. With **Sun at recorded time** off, or for a recording without a date, the sun stays where you put it.

## What is drawn

Under **Show** in the View panel:

| Switch | Objects |
|---|---|
| Aircraft | Aeroplanes and helicopters |
| Weapons | Missiles, bombs, rockets, shells and other projectiles |
| Ground Vehicles | Vehicles, armour, air defences and people on the ground |
| Ships | Everything at sea |
| Navaids | Navigation aids, waypoints and bullseyes |
| Static Objects | Buildings, aerodromes and anything tagged as static |
| Other | Whatever fits none of those |

And for the rest of the picture:

| Switch | What it shows |
|---|---|
| Labels | Name tags next to objects. They never overlap; the nearest objects get theirs first |
| Target locks | A line from each object to the target it has locked. See [below](#target-locks) |
| Latitude / longitude grid | The grid, with a finer one when the camera is low |
| Country borders | Borders of countries |
| Threat rings | See [Threat rings](Threat-rings) |
| Steerpoints & lines | A Falcon BMS pilot's flight plan. Shown only while one is loaded: see [Falcon BMS steerpoints](Falcon-BMS-steerpoints) |

## Target locks

When a recording says that an object has locked a target, a dashed, half-transparent line joins the two. Its dashes flow from the object holding the lock towards its target, and it has the colour of the object holding the lock.

- Two objects that have locked each other get two lines side by side, one flowing each way.
- An object with several locks gets a line to each target.
- A line is drawn only while both objects are shown. Hiding a kind of object under **Show** hides its locks too.
- The dashes keep flowing while playback is paused.

Not every recorder writes locks. The property is `LockedTarget`: see [ACMI file format](ACMI-file-format).

## Objects

Each object is drawn with a 3D model chosen from its name and type, in its side's colour. See [3D models](3D-models) and [Colours and coalitions](Colours-and-coalitions).

Distant objects are drawn larger than life so that they stay visible. Close to, they are their real size. [Preferences](Preferences) has the settings for this under **Object size**.

## Trails

Under **Trails** in the View panel:

| Setting | What it does |
|---|---|
| Show trails | The path each object has flown |
| Past | Seconds of trail behind each object |
| Future | Seconds of trail ahead of each object |
| Altitude lines | Vertical lines from the trail down to the ground |
| Spacing | Seconds of flight between altitude lines |
| Ribbon trails for aircraft | Aircraft and helicopters leave a band in the plane of their wings, dark on top and light underneath, so that rolls show at a glance |
| Width, Opacity | Of the ribbon. A width of 1 is about a wingspan |

Everything that is not an aircraft leaves a line.

## Units

**Units** at the bottom of the View panel switches the whole program between feet, knots and nautical miles, and metric.

## Light and dark themes

Three buttons at the right end of the menu bar set the look of the panels and menus:

| Button | Theme |
|---|---|
| Sun | Light |
| Moon | Dark |
| Monitor | Follow Windows' own light or dark setting. This is the default |

The choice is kept in your settings. It does not change the 3D view itself.

## Render information

**View › Render Information** shows the frame rate and how much is being drawn in the corner of the view: objects, models, trail segments and terrain tiles.

## See also

- [Cameras and controls](Cameras-and-controls)
- [Preferences](Preferences) for the settings changed less often
