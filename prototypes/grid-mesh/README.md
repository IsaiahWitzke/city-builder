# Prototype 5: grid mesh (marching squares, generated pieces)

A copy of [prototype 4](../grid-build/README.md) without any Kenney models. All pieces are generated in code: plain walls made of panels, low roofs, and party walls that follow the roof profile. Results and screenshots: [results/index.html](results/index.html).

## Run

```sh
cargo run                                  # catalog scene
cargo run -- --scene sandbox --demo        # sandbox with a demo town
cargo test
```

Use `cargo run` from this folder: the parameter file path is relative to the crate.

## Scenes and keys

As in prototype 4. `Tab` switches between the catalog and the sandbox.

- **Sandbox:** click a point to fill it, right click to empty it. `1`–`5`: type. `G`: family. `X`: clear.
- **Camera:** left drag or `Q` / `E` rotates, right drag or `WASD` pans, scroll zooms.
- **Lighting:** `L` preset, arrows sun, `[` `]` exposure, `O` SSAO, `F` fog, `M` tonemapping.

## Parameters

`assets/params.ron` has all sizes and colors. The app checks the file twice a second and builds all cells again when it changes. When the file has an error, the old values stay and the HUD shows the error.

| Parameter | Default | What it does |
|---|---|---|
| `wall_height` | 1.0 | Height of the walls (1 storey). |
| `wall_thickness` | 0.1 | Thickness of the walls, inside the building line. |
| `panel_width` | 0.5 | A wall face is divided into panels of about this width. |
| `roof_rise` | 0.2 | Height of a ridge above the wall top. The ridge is half a cell from the eave. |
| `roof_overhang` | 0.08 | How far a roof reaches past an outside wall. There is no overhang at a party wall. |
| `roof_thickness` | 0.04 | Height of the edge strip under an overhang. |
| `party_rise` | 0.06 | How far a party wall stands above the roofs next to it. |
| `party_thickness` | 0.12 | Thickness of a party wall. |
| `wall_colors` | 5 colors | Wall color for each type. |
| `roof_colors` | 3 colors | Roof color for each family. |
| `party_color` | 1 color | Party wall color. |

## Pieces

The slots, the standard cell, and the roof rules are the same as in prototype 4 (see its README). `src/pieces.rs` generates each slot in the standard cell:

- **`wall_half`:** a box on the line x = 0, from the middle of edge c0–c1 to the cell center, inside the building line. Its outside and inside faces are made of panels (`MeshData::panels`). Each panel is its own quad, so a later step can replace one panel with a detail: a window, a beam, or an inset.
- **Corners:** walls overlap at an outer corner, so `corner_outer` and `corner_diagonal` are empty. `corner_inner` closes the top of the wall at an inner corner. The slots stay, for corner details later.
- **Roof quarters:** each quarter is a height field over the quarter of c0.
  - Slope and gable rise toward the ridge line.
  - A hip takes the lower of two slopes, and a valley takes the higher.
  - The two triangles of a quarter meet on the diagonal through c0, where hips and valleys fold.
  - On open sides, the roof continues past the wall by `roof_overhang`, with an edge strip.
- **Gable:** a gable quarter also has a triangle that closes the end of the roof above the wall.
- **Party walls:** the top follows the higher roof next to the wall. It is high where it crosses a ridge, and low where both roofs end at an eave. `src/cases.rs` calculates this from the roof quarters on both sides.

All faces have UVs in world units, so textures can go on them later. The materials are double-sided, so the lighting is correct from both sides.

## Code

- `src/params.rs`: the parameters and their reload.
- `src/mesh.rs`: a small mesh builder: triangles, quads, panels, and an append that keeps faces correct for mirrored pieces.
- `src/pieces.rs`: the slots and their generated pieces.
- `src/cases.rs`: the pieces of one cell, roof overhangs, and party wall profiles. `src/roofs.rs`: ridges and roof quarters.
- `src/render.rs`: one mesh for each cell and material.
- `src/scenes.rs`, `src/grid.rs`, `src/camera.rs`, `src/lighting.rs`: as in prototype 4.
- `src/tests.rs`: unit tests.

## Options

`--scene catalog|sandbox`, `--demo`, `--lighting N`, `--yaw`, `--pitch`, `--distance`, `--focus x,y,z`, `--screenshot path.png`.

## Known limits

- 1 storey, square grid, and no doors or windows yet. Flat colors only.
- Some `--screenshot` runs save a completely black image. Another run gives a correct image. The cause is not known. It also happened in prototype 3.
