# Building Generation

**Status:** Proposed. Prototype 1 ([Visual Design](../../design/visual/README.md), 1.6) must confirm the approach.
**Parent:** [Technical Architecture](../README.md).
**Design:** [building-generation](../../design/visual/building-generation/README.md), [city-and-placement](../../design/city-and-placement/README.md).
**Related:** [building-placement](../building-placement/README.md) (footprints), [rendering](../rendering/README.md).

## 1. Purpose

Describe how the game makes 3D building geometry from a footprint, with the technique of Townscaper adapted to a city with no grid.

## 2. Requirements

From the [design doc](../../design/visual/building-generation/README.md):
- A footprint has up to six sides. The building on it can be simpler (one or two four-sided blocks).
- Standalone buildings can be L-shaped or T-shaped. Conjoined buildings are rectangles.
- Neighbors that share a footprint edge join: a shared wall, and roofs that meet.
- Conjoined buildings stay visually distinct, also when one family owns all of them. Merged houses are one building, so they have no seams inside.
- When a neighbor is demolished, the shared wall becomes an outside wall.
- Buildings with different heights, and footprints that share only part of an edge, join correctly.
- A building can have two or three storeys and an attic. A building cannot stand on top of another building.
- Each building has a door that faces the road or path that people use.
- All clients make the same building from the same input.
- Generation must be fast on phones and in browsers.

## 3. Background: how Townscaper works

Townscaper uses five layers:

1. **Irregular quad grid.** The game divides a hexagon into triangles, merges random pairs of triangles into quads, divides all shapes again into quads, and then relaxes the vertices. Every cell has four corners, but the grid looks organic.
2. **Voxels.** The player fills or empties one cell at one height, and selects its color. The player does not place walls or roofs.
3. **Modules on the dual grid.** Modules sit between voxels, not on them. Each module touches the corners of 8 voxels (4 at the bottom, 4 at the top). The pattern of filled and empty corners selects the module, as in marching cubes. So walls appear exactly where filled voxels meet empty voxels, and they change automatically when a voxel changes.
4. **Constraint solver.** When several modules are valid for the same corner pattern, a solver selects them with adjacency rules. Stålberg calls it wave function collapse; he says it is closer to model synthesis. The solver makes features that cover more than one cell (stairs, arches, roof types) and reduces repetition. It is deterministic.
5. **Cage deformation.** Artists model each module on a perfect square. The game stretches it to the four corners of its irregular quad.

Other details:
- Where two colors meet, special modules make a visible seam. Each new type of border adds modules (a "permutation explosion").
- Texturing uses one small palette texture and a screen-space line effect, so the game runs on low-end devices.

Sources:
- Oskar Stålberg, "Organic Towns from Square Tiles", IndieCade Europe 2019: https://www.youtube.com/watch?v=1hqt8JkYRdI
- Oskar Stålberg, "The Story of Townscaper", Konsoll 2021: https://www.youtube.com/watch?v=5xrRTOikBBg
- "How Townscaper Works: A Story Four Games in the Making", Game Developer: https://www.gamedeveloper.com/game-platforms/how-townscaper-works-a-story-four-games-in-the-making
- "Townscaper – the game which isn't a game", MCV/DEVELOP: https://mcvuk.com/business-news/when-we-made-townscaper/
- Irregular grid examples: https://sketchpunklabs.github.io/irregular_grid/
- Wave function collapse: https://github.com/mxgmn/WaveFunctionCollapse

## 4. Proposal

Townscaper has one global grid. Our city has no grid, so we use the same technique locally: one small quad grid for each building, joined to the grids of its neighbors.

### 4.1 Input

- Footprint polygon from [building-placement](../building-placement/README.md).
- Building type, number of storeys, material and color.
- The footprint edge where the door goes (the edge that faces the road or path).
- The neighbors that share an edge, and the shared parts of each edge.
- A seed made from the building ID.

### 4.2 Steps

1. **Blocks.** Fit one four-sided block into the footprint (conjoined building), or one or two blocks (standalone building, L or T shape). The part of the footprint that no block covers becomes a yard for props.
2. **Quads.** Divide each block into a small grid of quads with bilinear interpolation. The number of cells comes from a target cell size, so that modules keep the same scale on all buildings.
3. **Shared vertices.** Along each shared edge, both buildings use the same vertices. If only part of an edge is shared, the game adds vertices at the ends of the shared part on both sides.
4. **Voxels.** Each quad has one voxel for each storey, plus the attic. Each voxel stores the building ID, the building type, and the material or color.
5. **Module selection.** For each cell of the dual grid, the pattern of filled and empty corners gives a set of valid modules. A constraint solver selects one module for each cell, with adjacency rules. The rules include:
   - Where the building ID changes between two voxels, use a "distinct buildings" module: a seam, a ridge step, or a height offset.
   - Where the height changes, use wall and roof junction modules.
   - Put a door module on the door edge.
6. **Deformation.** Deform each module from its square to its quad (bilinear in the horizontal plane, linear in height).
7. **Props.** Add props for the building type in the yard and next to the door (for example, a bread oven, log piles, barrels).

### 4.3 Clusters and updates

- A **cluster** is a group of buildings that join through shared edges. The solver runs on one cluster at a time, not on the whole city.
- When a building is placed, demolished, or changed, the game generates its cluster again. Demolition removes voxels, so the old shared wall becomes an outside wall with no special code.

### 4.4 Where generation runs

- **Proposed:** on the client. The simulation needs only footprints and doors, not geometry.
- The server sends the footprint, the building parameters, and the seed. Each client makes the same geometry, because the generation is deterministic.

### 4.5 First module set

A first estimate for prototype 1:
- Walls: plain, window, door.
- Corners: outside and inside.
- Seam between distinct buildings.
- Roof: slope, ridge, gable end, eaves, ridge step, junction with a taller wall.
- Details: chimney, dormer.

Symmetry (rotation and mirroring) reduces the number of modules that artists must make.

## 5. Alternatives

- **One global irregular grid for the city, as in Townscaper.** Rejected: the design has free placement with no grid (see [city-and-placement](../../design/city-and-placement/README.md)).
- **Extrusion of the footprint with a straight-skeleton roof** (the standard method that Stålberg describes from The Division). Simpler, but weak where buildings join and where heights change. Fallback if the module approach fails.
- **Fixed rules with no solver.** Possible for the first prototype. A solver becomes necessary when the number of modules and rules grows.

## 6. Open questions

- How do we divide 5- and 6-sided footprints into one or two blocks? What are the limits on block angles?
- Target cell size?
- How do we match vertices on partially shared edges when the two buildings have different cell sizes?
- What does the solver do when no valid module exists (a contradiction)? Backtrack, or use a fallback module?
- Time budget for one cluster on a low-end phone?
- Texturing: one palette texture, as in Townscaper, or hand-painted textures?
- Which modules do we model first, and how many rules do they need?
