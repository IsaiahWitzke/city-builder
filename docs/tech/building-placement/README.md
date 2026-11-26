# Building Footprints and Placement

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md).
**Design:** [city-and-placement](../../design/city-and-placement/README.md).

## Purpose

Describe how the game calculates a building footprint when a player places a building.

## Scope

In scope:
- Ideal footprint for each building type.
- Snapping to roads and to neighboring building walls.
- Deformation into a polygon with four to six sides.
- Validity rules: corner angles, area, overlap with buildings and maintained roads.
- Shared walls and alleys.
- Placement preview on the client, and validation on the server.

Out of scope:
- Building appearance ([building-generation](../../design/visual/building-generation/README.md)).
- Road editing ([road-network](../road-network/README.md)).

## Open questions

- Which algorithm deforms the footprint?
- Snap distance and snap priority (road or neighbor first)?
- Exact limits for corner angles and area?
- Does the footprint affect production capacity or the number of workers?
- Can a player rotate a building before snapping?
- How does the preview handle slow network replies in multiplayer?
