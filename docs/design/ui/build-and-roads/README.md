# Build Menu, Placement, and Road Tools

**Status:** Proposed.
**Parent:** [UI Design](../README.md).
**Game design:** [city-and-placement](../../city-and-placement/README.md), [roads-and-transport](../../roads-and-transport/README.md), [businesses](../../businesses/README.md).
**Technology:** [building-placement](../../../tech/building-placement/README.md), [road-network](../../../tech/road-network/README.md).
**Mockup:** [mockup.html](mockup.html).

## Purpose

Let the player select a building type, place it, and draw and edit roads.

## Build menu

- Categories: Production, Housing, Storage, Markets.
- For each building type: construction cost, monthly land tax (see [businesses](../../businesses/README.md)), inputs and outputs.
- The prototype has the grain and logs production chains (see [economy](../../economy/README.md)).

## Placement mode

- The footprint preview follows the pointer and snaps to roads and neighboring walls (see [city-and-placement](../../city-and-placement/README.md)).
- The preview shows the deformed polygon and the snap targets.
- A placement bar shows: cost, land tax, number of sides, area, snap targets.
- An invalid placement shows the reason, for example a corner angle that is too sharp.
- Actions: Rotate, Cancel, Place.

## Road tools

- Tools: Draw road, Upgrade track, Edit nodes, Remove (own roads only, see [roads-and-transport](../../roads-and-transport/README.md)).
- Draw road: click to add nodes, double-click to end.
- A bar shows: length, construction cost, monthly maintenance.

## Open questions

- Building categories: are these four correct?
- Does the player rotate a building before it snaps, or does the snap control the rotation?
- How does the player add a node in the middle of a road?
- Is road removal a separate tool, or an action on the selected road?
- Mouse and touch input: see [camera-and-controls](../../visual/camera-and-controls/README.md).
