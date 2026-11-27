# Prototype 4: grid build (marching squares)

A throwaway Bevy prototype of the Townscaper model on a square grid: the player fills grid **points**, and each **cell** selects its pieces from the 4 points at its corners. Round 1 has 1 storey, gable roofs, and party walls. Results and screenshots: [results/index.html](results/index.html).

## Run

```sh
cargo run                                  # catalog scene
cargo run -- --scene sandbox --demo        # sandbox with a demo town
cargo test                                 # cases, roofs, party walls, the library file
```

Use `cargo run`, not the binary directly: the asset path is relative to the crate.

## Scenes

`Tab` switches between them.

- **Catalog:** row 1 shows each library slot alone in its standard cell. The red dots are the filled corners of the slot's standard situation. Rows 2 and 3 show patterns that use the slots together: single, row of 3, L, T, plus, 2 × 2, diagonal, courtyard, and two party walls.
- **Sandbox:** a 12 × 12 grid.
  - Click a point: fill it with the current key. Right click: empty it.
  - `1`–`5`: type (house, grain mill, bakery, sawmill, furniture workshop). `G`: next family. `X`: clear.
  - Points with the same key (family and type) join into one building. Different keys get a party wall.
  - Wall tint: type. Roof tint: family.

Camera: left drag or `Q` / `E` rotates, right drag or `WASD` pans, and scroll zooms. A click is a press and release within 5 px. Lighting keys as in the other prototypes: `L` preset, arrows sun, `[` `]` exposure, `O` SSAO, `F` fog, `M` tonemapping.

## The piece library

`assets/library.ron` lists the Kenney parts for each slot. The app checks the file twice a second and rebuilds all cells when it changes. When the file has an error, the old pieces stay and the HUD shows the error. When a model does not exist in `assets/town`, the HUD names it and the part is left out.

A part: `(model: "wall", position: (x, y, z), rotation: (x, y, z), scale: (x, y, z))`. The model is a file name in `assets/town` without `.glb`. Rotation is in degrees (about Y, then X, then Z). Position, rotation, and scale can be left out.

### The standard cell

- x and z from -0.5 to 0.5, y up. 1 unit = 1 storey. Walls are 1 unit high; roofs start at y = 1.
- Corners: c0 = (-x, -z), c1 = (+x, -z), c2 = (+x, +z), c3 = (-x, +z).
- Each slot is drawn for one situation. The code turns it (90° steps) and mirrors it to the other situations, then deforms it into the real cell (bilinear map). A mirrored part keeps correct faces.

### Slots

| Slot | Standard situation | What it is |
|---|---|---|
| `wall_half` | c0 filled, c1 empty | Wall on the line x = 0, from the middle of edge c0–c1 (z = -0.5) to the center. Building on -x, outside face +x. |
| `corner_outer` | only c0 | Outer corner at the center. |
| `corner_inner` | c0, c1, c3 (c2 empty) | Inner corner at the center. |
| `corner_diagonal` | c0 and c2 | Two outer corners meet at the center. |
| `joint_straight` | c0 and c1 | A straight wall passes the center (empty by default). |
| `roof_slope` | quarter of c0, ridge on line c0–c1, c1 same building | Slope from the ridge down to the eave at z = 0. |
| `roof_gable` | as `roof_slope`, c1 not the same building | Slope with a gable at x = 0. |
| `roof_hip` | quarter of c0, no ridge on its lines | Outer corner where ridges turn. Peak at c0. |
| `roof_valley` | ridges on both lines of c0, c2 not the same building | Valley down to the center. |
| `roof_flat` | ridges on both lines of c0, c2 the same building | Flat roof at ridge height. |
| `party_wall_half` | c0 and c1 are different buildings | Party wall on the line x = 0, from the middle of edge c0–c1 to the center. |

### Roof rules

- Ridges run along grid lines between two points of the same building.
- At the end of a row, the ridge continues to the outer wall: a gable. A point with no neighbors gets a ridge along X.
- Where a point has neighbors along both axes, its ridges do not continue past it: a hip at the outer corner.

## Code

- `src/grid.rs`: the square grid, keys, and the board of filled points.
- `src/cases.rs`: the pieces of one cell (walls and party walls on its edges, the corner of its case, roof quarters).
- `src/roofs.rs`: ridges and the roof quarter rules.
- `src/library.rs`: the slot file, parsing, and reload. `src/bake.rs`: Kenney models baked into one mesh, with mirror-safe triangle order.
- `src/render.rs`: one mesh per cell and material group. `src/scenes.rs`: the catalog and sandbox, editing, grid lines, and labels.
- `src/tests.rs`: unit tests. Copied from prototype 2: `camera.rs` and `lighting.rs`.

## Assets

`tools/copy_assets.sh` copies the whole Kenney Fantasy Town kit (CC0) from `../../asset-library/` (not in git) to `assets/town`, so the library can use any of its models.

## Options

`--scene catalog|sandbox`, `--demo`, `--lighting N`, `--yaw`, `--pitch`, `--distance`, `--focus x,y,z`, `--screenshot path.png`.

## Known limits

- 1 storey only. Heights (the no-overhang column model, 19 pieces) come later.
- Square grid only. Doors, windows, and other props are not placed yet.
- The placeholder walls are Kenney `wall` pieces scaled to half length, so their trim posts repeat every half unit.
