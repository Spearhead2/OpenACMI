# Graphs and Compare

Three panels plot values against time:

| Panel | Plots |
|---|---|
| **Graph 1** | The primary object |
| **Graph 2** | The secondary object |
| **Compare** | Both on the same axes, and what relates them |

Open them from the **View** menu if they are not showing.

## Choosing what to plot

**Plot…** at the top of a panel lists the quantities. Each one you tick gets a strip of its own:

- Altitude MSL, Altitude AGL
- Ground speed, IAS, CAS, TAS, Mach
- Vertical speed
- Heading, Pitch, Roll, AOA
- G, Turn rate

The list beside **Plot…** sets how much time the strips cover: the whole flight, or a window of 10 minutes, 2 minutes, 30 seconds or 10 seconds.

Docked to the left or right, the strips stack. Docked to the top or bottom, they sit side by side.

## Reading a graph

- The vertical line is the time on screen.
- Each strip shows its lowest and highest value, and the value at the time on screen.
- **Click or drag** in a strip to move playback to that moment.

### Estimated values

Where a recording lacks a quantity and OpenACMI estimates it (see [Telemetry panel](Telemetry-panel#estimated-values)):

- the line is **dashed**;
- the strip carries a **DERIVED** badge, or **PARTLY DERIVED** when only one of two objects is estimated;
- its title ends in "≈ derived".

"(no data)" in a title means the quantity is neither recorded nor possible to estimate.

## Compare

Compare needs both a primary and a secondary object. It draws the primary in **blue** and the secondary in **orange** on the same axes, so that you can see who was higher or faster and when.

It also plots four quantities that only exist between two objects, under "Between the two":

| Quantity | Meaning |
|---|---|
| Distance | How far apart they are |
| Closure rate | How fast that distance is shrinking. Positive while they close |
| Bearing to target | Direction from the primary to the secondary |
| Altitude delta | How much higher the secondary is than the primary |

The track selector above the 3D view also shows distance, bearing and altitude difference for the time on screen.

## Tips

- Pair a missile (primary) with its target (secondary) and plot distance and closure rate to see whether the shot had the energy to arrive.
- Plot G and turn rate together to find the hardest part of a turn, then click it to jump there.

## See also

- [Selecting objects](Selecting-objects)
- [Editing and saving](Editing-and-saving) to export the numbers behind a graph
