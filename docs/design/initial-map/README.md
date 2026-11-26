# Initial Map

**Status:** Decided for the V0 map content. Village size, map size, and the river are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 4.2 (Initial map), 6.1, and 14 (City Building).
**Visual:** [roads-and-terrain](../visual/roads-and-terrain/README.md).

## Purpose

Define the map that a V0 game starts on.

## Decisions

- **One hand-made map** in V0. Generated maps may come later.
- **Terrain:** about half forest and half open fields. In V0, forests and fields are scenery only (see [economy](../economy/README.md)).
- **The map is large.** Forests and fields cover most of it. Players usually zoom in on the town.
- **One dirt road** (a track) meanders through the map to the map edge. At its end is the spawn point, where the external merchant's carts and new people enter and leave (see [trade](../trade/README.md) and [population](../population/README.md)).
- **A small village** already exists along the road. AI families own its houses and businesses, people live there, and its production chains work. The economy works from the first minute, and players can buy existing businesses immediately.
- **Landmarks:** the village has the lord's house and the town council house. In V0 they are landmarks only, because politics is not in V0.
- **Human families start with money only.** There is no family home and no fixed start position. Each family chooses where to build.

## Proposals

### Village content

**Proposed.**
- About 5 AI families.
- One business of each V0 type (grain mill, bakery, sawmill, furniture workshop), plus one or two duplicates so that some competition exists from the start.
- Enough houses for about 16 people, who fill the jobs of the village businesses.

**Reasons:** a small, complete economy that players can join, buy into, or compete with.

### Map size

**Proposed.** The whole map is about 2 km × 2 km. The village is near the center, and the area that a town can grow into is about 500 m across.

**Reasons:** enough free land for several families, and a large forest for woodcutters later.

### Layout

**Proposed.**
- The village buildings stand along the dirt road.
- Good free land exists on both sides of the road and near the village, so that the first decisions are about location.
- The initial dirt road has no owner. Any family can upgrade it (see [roads-and-transport](../roads-and-transport/README.md)).

### No river in V0

**Proposed.** The V0 map has no river. The grain mill is a windmill or a horse mill.

**Reasons:** a river needs bridges, and bridges are public infrastructure, which depends on politics (see [politics-and-rivalry](../politics-and-rivalry/README.md)).

**Alternatives:** a river with a ford that slows carts.

## Open questions

- Does the map need a second spawn point, for example for a second neighboring town?
- Is the terrain flat, or does it have hills? See [roads-and-terrain](../visual/roads-and-terrain/README.md).
