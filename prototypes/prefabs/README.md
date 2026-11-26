# Prototype 2: prefabs, meeples, and daily life

A throwaway Bevy prototype. It has nine scenes. Each scene shows one topic, and all scenes stay available, so that any of them can be changed later.

## Run

```sh
cargo run                      # starts in the prefabs scene
cargo run -- --scene day       # starts in another scene
```

Use `cargo run`, not the binary directly: the asset path is relative to the crate.

## Scenes

Switch with `Tab` (next) and `Shift+Tab` (previous). The HUD shows the scene, what it shows, and its keys.

1. **`prefabs`:** the four V0 businesses (grain mill, bakery, sawmill, furniture workshop) in two kits, with four construction stages and the first people and handcarts.
   - `1`–`4`: stage. `K`: kit (Retro Fantasy textures or Fantasy Town flat colors). `C`: Kenney Mini Characters or the first toy figures. `T`: in Retro Fantasy buildings, Fantasy Town sails, chimney, and cart, or substitutes built from Retro Fantasy pieces.
2. **`meeples`:** meeples, version 2.
   - Front row: all looks (miller, baker, sawyer, furniture maker, traveller, external merchant, no job). Second row: bread in a basket, a chair on the back, a traveller's bundle, two cart pullers.
   - Behind: the baker works at the oven and the sawyer at the trestle (the log gets shorter). Smoke rises from the chimney and the oven. Four meeples walk a loop, one with a cart.
   - `V`: shape (peg with a round bottom, board-game meeple, pawn).
3. **`house`:** the V0 house, 2 × 2 with two storeys and one door for each of its 2 households. Four houses, two with timber and two with stone upper storeys. `1`–`4`: stage.
4. **`day`:** one day in a small town: the four businesses, four houses (7 households and 1 empty home), and a spawn point at the end of the road for the external merchant, newcomers, and leavers.
   - Morning: workers leave home in time for the work bell at 07:00. Some stop at the bakery and carry bread.
   - Work time: the baker and one sawyer work visibly. A miller delivers flour to the bakery and a sawyer delivers planks to the workshop, each away from work during the trip. The external merchant brings grain and logs.
   - At 08:24 a newcomer walks from the spawn point to the empty home. At 16:00 a meeple with no job walks from that home to the spawn point and leaves.
   - Evening: workers walk home at 18:00, some via the bakery. Night (21:30 to 04:30) lasts about 9 seconds.
   - One day is 300 seconds at 1x. `,` `.`: speed 1x, 2x, 3x. The lighting follows the time of day. `V`: meeple shape. `--hour H` starts at hour H.
5. **`families`:** three families (blue, gold, purple) on the four businesses and two houses. Meeples show no family; carts carry a cloth in the seller's color.
   - `V`: how the family shows: none, a banner on a pole, the roof in the family color, a sign over the door, or all three. `--option N` starts with option N.
6. **`roads`:** flat-color roads (grey with a darker edge), a beige track, and light green desire paths. Buildings stand along the roads. Meeples and carts follow shortest paths on the road graph; carts never use desire paths. `V`: meeple shape.
7. **`crowd`:** 300 meeples and 30 carts on random routes in the same town (`--crowd N`). The HUD shows the frame rate and the zoom level.
   - Zoom levels: near (all details), medium from camera distance 24 (no job items and no cargo), far from 42 (a colored dot for each meeple and cart).
   - `V`: meeple shape (the scene spawns again with the new shape).
8. **`deform`:** Fantasy Town buildings on four-sided footprints along a curved road. Each piece is mapped from the footprint rectangle onto the four-sided footprint (bilinear). Props move with the footprint but do not deform. `R`: deformed or rectangular. `--rectangular` starts rectangular.
9. **`block`:** an organic block of 1 × 1 houses around a courtyard with a well. The heights (0 = empty to 3 storeys) start from a hard-coded layout.
   - Left click on a cell: +1 storey. Right click: −1 storey. The HUD shows the cell under the mouse.
   - Shape from the heights:
     - The ridge is parallel to the road, but the gable faces the road when both side neighbors are lower or empty.
     - Walls show only where the neighbor does not cover them.
     - A roof end gets a gable where the neighbor is lower or empty.
     - Corner cells: an L-house when both arms have the same height (the roof turns the corner), a gable end to a road otherwise, or a garden when empty.
   - `C`: piece selection.
     - **Lookup table:** one piece set for each edge state, and same-height neighbors join into one roof.
     - **WFC:** each cell gets an upper wall material, a window type, a chimney or not, and a seam to the next cell or not. Joined cells agree on material and windows, cells with a seam differ, and each house has at most one chimney. After a click, only the cells near the click are solved again.
   - `N`: new WFC seed. `R`: deformed or rectangular footprints.

## Controls in all scenes

- Camera: left drag or Q / E rotates, right drag or WASD pans, scroll zooms.
- `Space`: pause.
- Lighting (as in prototype 1): `L` preset, arrows sun, `[` `]` exposure, `O` SSAO, `F` fog, `M` tonemapping. The `day` scene sets the lighting itself.

## Options

- `--scene prefabs|meeples|house|day|families|roads|crowd|deform|block`
- `--stage 1..4`, `--kit retro|town`, `--characters kenney|toy`, `--parts town|retro` (`prefabs`, `house`)
- `--shape peg|meeple|pawn`
- `--hour H` (`day`), `--option N` (`families`), `--crowd N` (`crowd`), `--rectangular` (`deform`, `block`)
- `block`: `--pieces table|wfc`, `--seed N`, `--clicks 19:2,15:1,4:-1` (height changes for cell:delta at the start; the HUD shows the cell number under the mouse)
- `--lighting N`
- `--yaw`, `--pitch`, `--distance`, `--focus x,y,z`: camera at start.
- `--screenshot path.png`: save a screenshot after the assets load, then exit.
- `--catalog "retro:roof,roof-side;town:windmill"`: show models in rows (one row for each `;` group) instead of a scene.

## Code

- `src/scenes/`: one module for each scene, and the scene switch (`mod.rs`).
- `src/prefab.rs`, `src/buildings.rs`: the prefab builder (both kits) and the buildings.
- `src/meeple.rs`: meeples version 2 (shapes, job items, cargo, walk bob, zoom levels). `src/people.rs`: the first people (prefabs scene) and the routes.
- `src/cart.rs`, `src/wood.rs`, `src/effects.rs` (smoke, work motions, shrinking log), `src/roadnet.rs` (road graph, ribbons, shortest paths).
- `src/bake.rs`: Fantasy Town models as plain triangle lists, baked into new meshes through a vertex mapping (`deform` and `block`).
- `src/block.rs`: block geometry (cell footprints along curved sides) and the shape rules from the heights. `src/pieces.rs`: the parts of each cell, and the WFC solver.

## Assets

`tools/copy_assets.sh` copies the models this prototype uses from `../../asset-library/` (not in git) to `assets/`. All packs are CC0; each folder has its license file.

- `retro/`: Kenney Retro Fantasy Kit (buildings, roofs, frame, props).
- `town/`: Kenney Fantasy Town Kit (all 167 models, 2.7 MB).
- `survival/`: Kenney Survival Kit (workbench, grinding wheel, box, tools).
- `furniture/`: Kenney Furniture Kit (chair, table, bench).
- `characters/`: Kenney Mini Characters.
- `avramania/`: Avramania free collection (grain sacks, flour sacks, loaves, barrels, the well).
- `textures/retro/`: Kenney Retro Textures Fantasy (ground and road).

Scale: 1 world unit = 1 storey (about 3 m). `src/kit.rs` has one scale factor for each pack.

Fixes for the Retro Fantasy GLB files (`src/kit.rs`, `src/main.rs`):

- Every material has `KHR_materials_unlit`, so lighting had no effect. The materials are made lit and non-metallic after they load.
- On the narrow wood pieces (`structure*`, `wall-pane*`, `ladder`, `fence-wood`, `pulley`, `overhang`), each face samples one column of `planks.png`, so the wood looked flat. Those meshes get box-projected UVs (2 repeats per storey, grain along the longer side) on a copy of the mesh. Changing a mesh that is already on the GPU made the whole frame black in Bevy 0.20, so the prototype never changes loaded meshes; it adds new ones.

## Known limits

- The `day` scene uses fixed itineraries for one day. There is no simulation: no stock, no choices, no pathfinding.
- In the `crowd` scene, the frame rate is capped by the display (about 120 FPS on the test machine), so the headroom is not measured.
- The `families` roof option recolors every strong red of the Fantasy Town color map on the roof pieces only.
- In the `deform` scene, the windmill sails, props, and smoke move with the footprint but are not deformed.
- Kenney characters play `walk` only, also when they pull a cart (`prefabs` scene).
- The Survival Kit `box` (bakery crates in Fantasy Town) still looks like a modern box.
- In the `block` scene, a 1-cell roof is two half-width `roof-high` slopes, so it is steeper than the kit's roofs. Fantasy Town has no separate stone upper wall, so the WFC materials are plaster, timber, and framed timber.
- In the `block` scene, the bench in the garden and the well are rigid; all other parts deform.
