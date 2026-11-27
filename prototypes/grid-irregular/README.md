# Prototype 6: irregular grid (Townscaper grid)

A copy of [prototype 5](../grid-mesh/README.md) with the Townscaper grid in the sandbox: a hexagon of triangles, joined in random pairs, divided into quads, and relaxed. The pieces and parameters are the same as in prototype 5, but they work on any grid of 4-sided cells. The roofs follow the Townscaper rules: 2-wide buildings get one big gable roof, and other wide shapes get a flat terrace. Results and screenshots: [results/index.html](results/index.html).

## Run

```sh
cargo run                                  # sandbox on a Townscaper grid
cargo run -- --demo                        # with random building clusters
cargo run -- --demo --square               # the same on a square grid, for comparison
cargo run -- --demo --seed 2               # another Townscaper grid
cargo run -- --demo --simple-roofs         # the roof rules of prototype 5, for comparison
cargo run -- --scene catalog               # the slot catalog (square grid)
cargo test
```

## Keys

- **Sandbox:** click a point to fill it, right click to empty it. `1`–`5`: type. `G`: family. `X`: clear.
- **Grid:** `T` switches between the Townscaper grid and a square grid. `N` makes a new Townscaper grid (next seed). Both start a new board.
- **Roofs:** `R` switches between the Townscaper roof rules and the simple rules of prototype 5.
- `Tab`: catalog or sandbox.
- **Camera:** left drag or `Q` / `E` rotates, right drag or `WASD` pans, scroll zooms.
- **Lighting:** `L` preset, arrows sun, `[` `]` exposure, `O` SSAO, `F` fog, `M` tonemapping.

## The grid

`src/grid.rs` makes the Townscaper grid in 4 steps, as Oskar Stålberg describes it:

1. **Triangles:** a hexagon of equilateral triangles. It has 6 triangles from the center to each side, and each triangle side is 2 units.
2. **Random pairs:** each shared edge, in random order, joins its two triangles into a quad when neither is used yet. Some triangles stay alone.
3. **Divide:** each quad or triangle is divided from its center to the middle of each side. A quad gives 4 cells, and a triangle gives 3. Now all cells have 4 sides, and the cells are about 1 unit wide.
4. **Relax:** in 60 steps, each cell pulls its corners toward the closest square of the same size. Points on the boundary do not move.

The result has more than 300 cells (the tests check this for 5 seeds). Inner points have 3 to 6 neighbors. A seed makes the same grid each time.

All other code works on any grid of 4-sided cells:

- **Points and cells** have ids. Each cell lists its 4 corner points counterclockwise, in the order of the standard cell.
- **Neighbors** are the points along grid lines. **Opposite** is the neighbor that continues a grid line through a point: the one with the largest angle, if that angle is at least 130°.
- **Pieces** go into each cell through the bilinear map, so they deform into the irregular quad.

## Roof models (Townscaper rules)

As in Townscaper, each building (a connected group of points with the same key) gets a roof model from its shape. A **full cell** is a cell with all 4 corners in the building.

- **Rows:** no full cells, so the building is 1 point wide everywhere. The row rules below apply.
- **Strip:** the full cells form one chain, each entered through the cell edge opposite the one it was left by, and every point of the building is a corner of that chain. The building is 2 points wide everywhere, and it can bend with the grid. It gets one big roof: the ridge runs down the middle of the chain, 2 × `roof_rise` above the wall top. The rows of points are 1 × `roof_rise` up, and the eaves are at 0. Each end gets a gable.
- **Terrace:** any other shape (wider than 2, or 2 wide with a 1-wide part). It gets a flat roof (`terrace_color`) with a parapet (`terrace_parapet`), and no overhang.

`R` (or `--simple-roofs`) switches to the simple rules of prototype 5: every building uses the row rules, with flat tops inside blocks.

### How the roofs are built

- Each roof quarter has 4 heights: at its corner point, at the middles of its two cell edges, and at the cell center. Its two triangles meet on the diagonal through the corner, where hips and valleys fold. On open sides, the roof continues past the wall by `roof_overhang` along the same planes.
- Each outside wall rises to just under the roof above it. This makes the gable ends of rows and strips, and the parapet of a terrace.
- A party wall rises to the higher roof next to it, plus `party_rise`.

### Row rules on an irregular grid

The rules of prototypes 4 and 5, with grid lines instead of x and z:

- A ridge joins two neighbor points of the same building.
- **End of a row** (one neighbor): the ridge continues along the opposite grid line to the outer wall, which gives a gable. If no grid line is straight enough (for example at a point with 3 neighbors), there is no gable, and the end gets a hip.
- **Single point:** the ridge follows the straightest line through the point.
- **Turn or branch** (two or more neighbors): ridges do not continue past the point, which gives a hip at the outer corner.

## Code

As in prototype 5, plus:

- `src/grid.rs`: the general grid, the square grid, and the Townscaper grid.
- `src/roofs.rs`: the roof model of each building (rows, strip, terrace) and the roof heights.
- `src/cases.rs`: the pieces of one cell, with the heights of its roof quarters, wall fills, and party walls.
- `src/rng.rs`: the random number generator for the grid and the demo.
- `src/scenes.rs`: the sandbox with both grids, and the demo: 2-wide strips, 1-wide rows, and a few blobs.

## Options

`--scene catalog|sandbox`, `--demo`, `--square`, `--seed N`, `--simple-roofs`, `--lighting N`, `--yaw`, `--pitch`, `--distance`, `--focus x,y,z`, `--screenshot path.png`.

## Known limits

- One hexagon. Townscaper joins many hexagons into an endless grid; that comes later if needed.
- Strips that bend at a point where 3 or 5 cells meet get a bend in their ridge, and the roof folds there.
- A few gable tips show a small light speck where the overhang meets the wall top.
- The roof model of a building can change when one point changes, so every edit builds all cells again.
- 1 storey, no doors or windows, flat colors.
- Some `--screenshot` runs save a completely black image. Another run gives a correct image.
