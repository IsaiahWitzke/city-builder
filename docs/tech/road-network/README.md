# Road Network and Desire Paths

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md).
**Design:** [roads-and-transport](../../design/roads-and-transport/README.md).

## Purpose

Describe the data model for roads, tracks, and desire paths, and how they change over time.

## Scope

In scope:
- Graph of nodes and lines (straight or curved).
- Road types: desire path, track, road.
- Drawing, upgrading, and editing roads (add and move nodes).
- Ownership and maintenance by families.
- Formation of tracks from traffic, and decay of unused tracks.
- Effects of road edits on buildings that snapped to the road.

Out of scope:
- Route selection ([pathfinding-and-agents](../pathfinding-and-agents/README.md)).
- Road appearance ([roads-and-terrain](../../design/visual/roads-and-terrain/README.md)).

## Open questions

- Straight segments or curves (for example, Bézier or arcs)?
- How do we merge nearby trips into one candidate line?
- Traffic thresholds for formation and decay?
- How do we prevent road spam (see [roads-and-transport](../../design/roads-and-transport/README.md))?
- Spatial index for queries (for example, R-tree or uniform grid)?
- Road maintenance cost and its effect on road quality?
