# Building Appearance and Procedural Generation

**Status:** Stub, with some decisions.
**Parent:** [Visual Design](../README.md).
**Game design:** [city-and-placement](../../city-and-placement/README.md).
**Technology:** [tech/building-generation](../../../tech/building-generation/README.md).

## Purpose

Describe how buildings look, and how the game generates them on deformed footprints with variation.

## Decisions

- **Storeys:** a building can have two or three storeys and an attic. Prototypes decide which maximum looks and feels better. A building cannot stand on top of another building.
- **Building shape and footprint:** the footprint can have up to six sides. The building on it does not have to follow every side. A four-sided building on a six-sided footprint is acceptable.
- **Joined buildings:** buildings can join with neighbors. A building with a strange six-sided footprint can be joined to its neighbors on several sides, so the player sees only some of its sides.
- **Standalone buildings** can be L-shaped or T-shaped (two four-sided blocks).
- **Conjoined buildings** are simple rectangles. When the footprints of neighbors share an edge, the game joins the buildings: they share a wall, and their roofs meet. A row of conjoined buildings looks like one long building with several houses in it.
- Buildings of different types can join, for example a house and a bakery.
- **Roofs of conjoined buildings** always join when two buildings are next to each other. Ownership has no effect: buildings of the same family and of different families join in the same way.
- **Each conjoined building stays visually distinct**, also when one family owns all of them. Possible methods: a small difference in roof height, a step in the ridge, a different roof color, or a seam piece at the shared wall.
- **Merged houses** (see [population](../../population/README.md)) are one building, so they look like one building: one roof, steps where the heights change, and no seams inside.
- **Demolition:** when a neighbor is demolished, the shared wall becomes an outside wall, as in Townscaper.
- **Different heights and partial edges:** the game selects modules with adjacency rules, as in Townscaper (wave function collapse or model synthesis). Example: if building A is next to a taller building B along an edge, A can only use roof modules X, Y, or Z on that edge. This is a local rule for building modules. It is different from the city layout, where wave function collapse is rejected (see [city-and-placement](../../city-and-placement/README.md)).

## Concept art

![Toy diorama buildings](references/toy-diorama-buildings.jpeg)

Observations:
- Each building uses the same small set of parts: timber frame, plaster, and stone walls; thatch, tile, and slate roofs; chimneys; doors; small windows.
- Many buildings are two four-sided blocks with crossed gable roofs (an L or T shape). This suggests a generation method: split the footprint into one or two four-sided blocks, and give each block a gable roof. This can replace hip roofs from a straight-skeleton algorithm.
- The building type is visible from props outside the building: a bread oven for the bakery, log piles for the woodcutter, a water wheel for the mill, tables for the workshop.

![Toy diorama conjoined houses](references/toy-diorama-conjoined-houses.jpeg)

Observations:
- Conjoined houses are rectangles with one ridge along the row.
- With the same roof color, the roofs merge into one continuous roof. Each house keeps its own door, porch, and dormers.
- With different roof colors, each house has its own roof, and the roofs meet at the shared wall.
- A house and a bakery can join although they have different heights and shapes. The bakery is lower, with a large oven on top.

## Scope

In scope:
- Appearance of each building type, and how a player recognizes the type.
- Generation technique (cage deformation, blocks with gable roofs, procedural walls and roofs, or a mix).
- How the game fits one or two four-sided blocks into a footprint with up to six sides.
- Variation and randomization: materials, roof shapes, windows, number of storeys, details.
- Seeds, so that all clients generate the same building.
- Shared walls between joined neighbors.
- Doors: each building has a door that faces the road or path that people use (see [Visual Design](../README.md), 1.4).
- Props for each building type.
- Construction stages and damage or decay.
- Indication of the owner family.

Out of scope:
- Footprint calculation ([building-placement](../../../tech/building-placement/README.md)).
- Rendering technique ([rendering](../../../tech/rendering/README.md)).

## Open questions

- Cage deformation, blocks with gable roofs, or both?
- What fills the part of the footprint that the building does not cover (a yard, props, or ground)?
- Which method shows that conjoined buildings are distinct: roof height, ridge step, color, or seam pieces?
- Which modules and adjacency rules are necessary for buildings with different heights, and for footprints that share only part of an edge?
- How does the game select the door position? What happens to the door when a road moves?
- How much variation is good, and how much makes the city look noisy?
- Do buildings change appearance with wealth or upgrades?
- How does a player see the owner family (flags, colors, signs)?
