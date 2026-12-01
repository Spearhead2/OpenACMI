# Preferences

**File › Preferences…** holds the settings you change less often. The ones you change while watching a recording are in the **View** panel: see [The 3D view](The-3D-view).

- Changes apply as you make them, except those marked **restart**, which take effect the next time OpenACMI starts.
- Hover any setting for what it does.
- Each section has **Reset to defaults**.
- Settings are saved when OpenACMI closes. See [Settings and cache files](Settings-and-cache-files).

## File association

Whether double-clicking a recording opens it in OpenACMI. See [Installation](Installation#open-recordings-by-double-click).

## General

| Setting | |
|---|---|
| Units | Feet, knots and nautical miles, or metric, throughout the program |
| 3D model folder | The folder with your own models. See [3D models](3D-models) |
| Background | Colour of space behind the globe |
| Anti-aliasing | Smoother edges in the 3D view, for a little GPU time. *Restart* |
| Keep one frame in | Thins a recording as it loads. 1 keeps everything. Raise it only for a file too large for your memory. Applies to the next file opened |

## Camera

| Setting | |
|---|---|
| Field of view | Vertical field of view of the 3D view |
| Mouse orbit speed | How far the view turns for each pixel dragged |
| Keyboard orbit speed | How fast the arrow keys turn the view |
| Tracking distance | How far from an object the Tracking camera starts |
| Free camera speed | Starting speed in Free flight. The wheel changes it as you fly |

See [Cameras and controls](Cameras-and-controls).

## Cockpit HUD

| Setting | |
|---|---|
| Show in cockpit view | The head-up display over the cockpit view |
| Colour | Colour of the symbols |
| Size | Size of the symbols |

See [Cockpit view and HUD](Cockpit-view-and-HUD).

## Threat rings

| Setting | |
|---|---|
| Show | Rings around air-defence sites |
| Ranges | Engagement range, detection range, or both |
| Drawn as | A wall, a circle on the ground, or both |
| Merge nearby sites | One detection ring for sites of one side that stand together |
| Opacity | How solid the rings are |
| Selected objects only | Rings only for the sites of the primary and secondary objects |

See [Threat rings](Threat-rings).

## Objects and labels

| Setting | |
|---|---|
| Labels | Name tags next to objects |
| Most labels shown | Labels are drawn for at most this many objects, nearest first |
| Primary–secondary line | Colour of the line joining the two selected objects |

## Object size

Objects are far too small to see at real size from any distance, so OpenACMI enlarges them.

| Setting | |
|---|---|
| Enlarge distant objects | Off draws everything at real size |
| Smallest size on screen | The size an enlarged model keeps on screen |
| Largest enlargement | A model is never drawn more than this many times life size, so from far enough away it shrinks and vanishes |
| Real size within | Closer than this, models are not enlarged. 0 enlarges at any distance |
| Weapons | Size of enlarged weapons, relative to other objects |
| Static objects | Size of enlarged buildings, navaids and other fixed objects, relative to other objects |
| Model scale | Size of every model relative to real life, at any distance |

## Trails

| Setting | |
|---|---|
| Most points per trail | Longer trails are thinned to about this many points |
| Altitude line spacing | Seconds of flight between the vertical lines dropped to the ground |
| Ribbon trails | Aircraft leave a band in the plane of their wings, which shows rolls |
| Ribbon width | 1 is about a wingspan |
| Ribbon opacity | How solid ribbons are at their most visible |

## Sun and lighting

| Setting | |
|---|---|
| Sun lighting | Light the globe and objects from the sun. Off shows everything fully lit |
| Night-side brightness | How much light reaches surfaces facing away from the sun |
| Sun at recorded time | Put the sun where it really was at the recording's date and time |
| Fixed sun longitude, Fixed sun latitude | Where the sun is overhead when it is not following the recording, or the recording has no date |

## Sky and world map

| Setting | |
|---|---|
| Atmosphere | Sky, haze and the blue rim of the planet |
| Amount of air | 1 is the real atmosphere. Less is clearer, more is hazier |
| Sky brightness | Brightness of the sky and haze |
| Stars | The stars visible to the naked eye, placed for the recorded date and time |
| Star brightness | Brightness of the stars |
| World map image | A picture of your own to use for the flat world map. Empty for the built-in one. *Restart* |
| World map width | The map is scaled down to at most this many pixels across. *Restart* |

## Terrain

| Setting | |
|---|---|
| Download tiles | Fetch terrain and imagery over the internet. Off uses only what is already on disk |
| Finest detail level | The deepest level of detail downloaded. 12 is about 30 m between height samples |
| Sharpness | How many screen pixels a terrain sample may cover before more detail loads. Lower is sharper and downloads more |
| Height exaggeration | Multiplies terrain heights. 1 is true to scale |
| Simultaneous downloads | How many tiles are fetched at once |
| Elevation server | Address of the elevation tiles |
| Cache folder | Where downloaded tiles are kept. Empty for the usual place |
| Downloaded tiles | Disk space the tiles take, with buttons to measure again and to clear them |

See [Settings and cache files](Settings-and-cache-files#the-tile-cache).

## Satellite imagery

| Setting | |
|---|---|
| Brightness | 1 is as served |
| Saturation | Colour strength. 1 is as served, 0 is grey |
| Contrast curve | Below 1 lifts dark areas such as forest |
| Relief shading | How strongly hill shading is laid over the imagery |
| Imagery server | Address of the imagery tiles. Mind the server's terms of use |
| Server's finest level | The deepest level the imagery server has. Closer views enlarge it |
| Credit line | Shown in the corner of the 3D view while imagery is on |

### Using another map

Any server of Web-Mercator "XYZ" tiles can stand in for the satellite imagery. Put its address in **Imagery server** with `{z}`, `{x}` and `{y}` where the tile numbers go, set **Server's finest level** to what it offers, and put the credit it requires in **Credit line**. Check the server's usage policy first.

## Grid and borders

| Setting | |
|---|---|
| Grid spacing | Degrees between lines of latitude and of longitude. *Restart* |
| Grid colour | Colour of the grid and of the equator. *Restart* |
| Fine grid spacing | A finer grid that appears when the camera is low. *Restart* |
| Fine grid below | Camera altitude under which the fine grid shows |
| Border colour | Colour of country borders. *Restart* |
