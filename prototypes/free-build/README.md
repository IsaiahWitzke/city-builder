# Prototype 3: free building

A throwaway Bevy sandbox. The player draws roads and places 1 × 1 house units anywhere. It continues the `block` scene of [prototype 2](../prefabs/README.md): the same wall, roof, and WFC rules, but on a neighbor graph instead of a fixed ring of cells.

## Run

```sh
cargo run                  # one curved road across the map
cargo run -- --demo        # the road, a crossing road, and rows of houses
cargo run -- --empty       # grass only
cargo test                 # roads, snapping, roofs, looks
```

Use `cargo run`, not the binary directly: the asset path is relative to the crate.

## Tools

The HUD shows the tool, its keys, and a status line. When a placement or a road is invalid, the status line gives the reason.

1. **House**
   - Click on grass: place a unit with 1 storey. The green box shows where it goes; a red box is invalid.
   - Click on a unit: +1 storey (at most 3). Right click: −1 storey. At 0, the unit goes.
   - `R`: turn the unit by 15°. This applies only away from roads, and it selects which side attaches to a house.
2. **Road**
   - Click: add a point. Double-click or `Enter`: finish the road.
   - Right click: remove the last point. `Esc`: cancel.
   - An end on a node joins that node. An end on a road makes a junction. A crossing with a road also makes a junction.
   - A road through a house is red and cannot be built.
3. **Edit nodes:** drag a node. When the road then goes through a house, the release puts the node back. Houses never move. When their road moves away, their side gets windows instead of a door to the road.
4. **Delete road:** click a road segment (between two junctions or ends) to delete it.

Other keys:
- `C`: lookup table or WFC pieces.
- `N`: new WFC seed.
- Camera: left drag or `Q` / `E` rotates, right drag or `WASD` pans, and scroll zooms. A click is a press and release within 5 px, so drags still move the camera.
- Lighting (as in prototype 1): `L` preset, arrows sun, `[` `]` exposure, `O` SSAO, `F` fog, `M` tonemapping.

## Placement rules

- **Road snap:** with a road center line within 1.5 units of the road edge, the front of the unit lies on the road edge. The front follows the curve, and the back is 1 unit behind it.
- **Neighbor snap:** a side within 0.35 units of a free side of a house takes that house's corners (a shared wall). Along a road, the unit continues 1 unit along the road from the shared wall. When a unit fills a gap, it deforms to touch both neighbors.
- **Away from roads:** the unit attaches next to the nearest free side of a house (cursor within 0.6 units of the middle of that space), or stands alone.
- **Behind a row:** when the road placement is invalid but a placement next to a house is valid, the unit attaches there. This is how a second row forms.
- **Valid:** convex, corner angles 60°–120°, area 0.6–1.5, not on a road, no overlap. A unit either shares a wall with a house or keeps at least 0.5 units (1.5 m) away from it. Units that touch only at one corner are permitted (the inside of an L).

## House shapes

- Each side of a unit is a road, open, or another unit (with that unit's side). The sides are calculated again after each change.
- Same-height neighbors join into one roof, as in `block`. The roof turns the corner (L-house) when the unit has a same-height neighbor on its back, and that neighbor joins with its lateral side. The unit must also have a same-height neighbor on exactly one lateral side.
- The door is on a side that faces a road, else on the front, else on any open side.
- WFC: a house is a group of joined units without a seam between them. One house has one material, one window type, and one chimney. Houses across a seam have different materials. The house with the fewest allowed materials is solved first. After a change, only the units within 2 steps of the change are solved again. The area grows when it has no solution.

## Code

- `src/roads.rs`: road graph with stable ids, Catmull-Rom curves, nearest node or edge, split, add with crossings, move, delete, ribbons, and junction polygons.
- `src/units.rs`: units, the neighbor graph, and the roof rules.
- `src/placement.rs`: the preview footprint: road snap, neighbor snap, and the validity checks.
- `src/pieces.rs`: the Fantasy Town pieces of one unit, and the WFC solver.
- `src/sandbox.rs`: the state (roads, units, looks) and the units whose meshes must be built again.
- `src/tools.rs`: the four tools, picking, and the preview shapes. `src/render.rs`: meshes for units, roads, and previews.
- `src/geom.rs`: 2D distance and overlap tests. `src/tests.rs`: unit tests.
- Copied from prototype 2: `bake.rs`, `lighting.rs`, `rng.rs`, and `camera.rs` (with a lock for node drags). `kit.rs` keeps only the Town pack.

## Assets

`tools/copy_assets.sh` copies the 15 Kenney Fantasy Town models that this prototype uses, and the color map, from `../../asset-library/` (not in git) to `assets/town/`. The pack is CC0.

## Options

- `--demo`, `--empty`
- `--seed N`, `--pieces table|wfc` (WFC is the default)
- `--lighting N`
- `--yaw`, `--pitch`, `--distance`, `--focus x,y,z`: camera at start.
- `--screenshot path.png`: save a screenshot after the assets load, then exit.

## Known limits

- No undo, no save and load.
- Units are 1 × 1 only. A unit always has four sides.
- A T-shape (a unit with same-height neighbors on both lateral sides and on its back) has a straight roof, and the back unit's roof runs into it.
- The front wall of a unit is straight. On the outer side of a tight curve, it can reach up to 0.08 units into the road edge.
- `Delete road` deletes one segment. A road with junctions has several segments.
- Moving a node does not merge it with another node.
- There are no dead-end caps on roads.
