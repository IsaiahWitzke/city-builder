# City and Building Placement

**Status:** Decided for layout and placement rules. Capacity, alleys, road crossings, and zones of control are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 4.1, 4.2, 8.1, 8.2, and 16.4.
**Technology:** [building-placement](../../tech/building-placement/README.md), [building-generation](../../tech/building-generation/README.md).
**Visual:** [building-generation](../visual/building-generation/README.md), [map-modes](../visual/map-modes/README.md).
**UI:** [build-and-roads](../ui/build-and-roads/README.md).

## Purpose

Define how families use space in the shared city: where they can build, how buildings fit together, and how zones of control appear.

## Decisions

### Shared city

- All families operate in the same city. The city is not divided into territories.
- Families compete for valuable locations: access to roads, proximity to suppliers, customers, and workers, and room to expand.
- The physical layout of the city is part of the economic game.

### Zones of control

- Players do not draw zones of control. They emerge from where each family's buildings are.
- Map modes highlight the buildings of each family.
- A family's businesses work best when they are close together, because long deliveries cost delivery fees and take workers away from production (see [roads-and-transport](../roads-and-transport/README.md)).
- Hostile actions that use zones of control are not in V0 (see [politics-and-rivalry](../politics-and-rivalry/README.md)).

### Land

- There is no grid, no fixed plots, and no wave function collapse for the city layout.
- Land that nobody uses is free. A family pays only for the building that it places there.
- Free land has no building on it and no road that another family maintains.
- Families own buildings, not land. After placement, a building's footprint does not change.
- There are no development rights and no restrictions on use.

### Building placement

- Each building type has an ideal footprint.
- When the player places a building, its edges snap to nearby roads and to the walls of neighboring buildings.
- The footprint deforms into a polygon that fills the available space. Four sides is normal. Five or six sides are permitted when they fit better.
- Limits on corner angles and area keep the shapes believable. If the space does not satisfy the limits, the placement is invalid.
- The player decides the space between buildings. A snap to a neighbor makes a shared wall, as in a medieval row of houses. A gap leaves an alley where a path can form later.

### Building states

- **Under construction:** several stages of completeness (see [businesses](../businesses/README.md) for construction sites).
- **Operating.**
- **Abandoned:** several stages of disrepair. Not in V0.
- Each building type has a visual model for each state and stage. Roads under construction also have construction stages.

### Rules for buildings and roads

- A family can build over a desire path or a track.
- A family cannot build over a road that another family maintains.
- A family cannot edit a road that another family maintains.
- When a family moves a road, buildings that snapped to it stay where they are. Carts and people still need to reach them, so new desire paths form between them and the moved road.

## Proposals

### Footprint and capacity

**Proposed.** In V0, the footprint shape and area do not change a business's capacity or jobs. They depend only on the building type. The land tax depends on the building type and on the footprint area (see [businesses](../businesses/README.md)).

**Reasons:** placement stays a spatial decision, not an optimization of square meters. Balance is easier.

**Alternatives:** capacity grows with area (more depth, but players then optimize shapes).

**See also:** "Businesses that merge" (see [businesses](../businesses/README.md)) proposes that a merged business gets more capacity as it grows.

### Minimum alley width

**Proposed.** Two buildings either share a wall or leave a gap of at least 1.5 m. Smaller gaps are invalid.

**Reasons:** prevents thin unusable slivers between buildings. A 1.5 m gap is wide enough for a person to walk through.

### Roads and buildings

**Proposed.** A road cannot cross a building. A player can draw a road only over free land, desire paths, tracks, and the player's own roads.

### Zone of control calculation

**Proposed (display only in V0).**
- Each building gives influence to the area around it. The influence decreases with distance.
- Each point of the map belongs to the family with the most influence there, if that influence is above a threshold.
- The family control map mode shows the result as colored areas.

**Reasons:** the result follows clusters of buildings and has no sharp shapes from single buildings.

**Alternatives:** a convex hull around each family's buildings (simple, but large empty areas); Voronoi cells around buildings (every point belongs to someone).

## Open questions

- Ideal footprint size and area limits for each building type.
- Can a family upgrade or extend a building after placement? For houses: height upgrades, and merging with neighbor houses of the same family (see [population](../population/README.md)). Other building types are open.
- What fills the part of a footprint that the building does not cover? See [building-generation](../visual/building-generation/README.md).
