# Prototype 1: building generation

Throwaway prototype. See [docs/design/README.md](../../docs/design/README.md), section 1.6, and [docs/tech/building-generation](../../docs/tech/building-generation/README.md).

It deforms Kenney "Modular Buildings" pieces (CC0) onto irregular quads with bilinear cage deformation, and shows:
- four single houses on a square, a trapezoid, a skewed quad, and an irregular quad;
- a curved row of conjoined houses with a different roof color for each house;
- a curved row of conjoined houses with one roof color;
- a road graph: cobblestone roads in front of the houses with junctions, a dirt track, and desire paths;
- the rows and single houses built from either the Kenney "Modular Buildings" pack or the Kenney "Retro Fantasy Kit" (CC0);
- a strip of houses built only from the Retro Fantasy Kit (`src/fantasy.rs`): a cottage, a half-timbered townhouse, a shop with an awning and props, an L-shaped house with a corner roof, an open timber barn, and a three-storey house.

## Run

```sh
cargo run
```

`rust-toolchain.toml` pins Rust 1.97.1 (the minimum version for Bevy 0.20). Rustup installs it automatically for this folder only.

Controls: left drag or Q/E to rotate, right drag or WASD to pan, scroll to zoom, P to switch between the Kenney and the medieval palette, T to cycle ground textures (Kenney retro, toy, Grab3D cozy), G to switch the technique for tracks and desire paths (ribbons or painted ground), K to switch the kit of the rows and single houses, B to switch the fantasy-kit building textures (Kenney or Grab3D cozy).

Lighting controls: L to cycle presets (noon, morning, golden hour, overcast, dusk), arrow keys to move the sun, [ and ] for exposure, O for screen-space ambient occlusion, F for fog, M to cycle tone mapping. The bottom line of the screen shows the current values (`src/lighting.rs`).

Options:
- `--screenshot <path>`: save a screenshot after 90 frames and exit.
- `--yaw <degrees>`, `--pitch <degrees>`, `--distance <units>`: start camera.
- `--focus <x,y,z>`: point that the camera looks at.
- `--kenney-palette`: start with the original Kenney palette.
- `--textures retro|toy|cozy`: start ground texture set.
- `--paths ribbon|painted`: start technique for tracks and desire paths.
- `--kit modular|fantasy`: start kit for the rows and single houses.
- `--building-textures kenney|cozy`: start texture set for fantasy-kit buildings.
- `--lighting <0-4>`: start lighting preset.

## Palette

`assets/palettes/medieval.png` comes from `tools/make_palette.py`. The script keeps the strip layout of the Kenney palette and changes the colors to colors from the concept art. To change a color, edit `TARGETS` in the script and run it (it needs `numpy` and `matplotlib`):

```sh
python tools/make_palette.py
```

Roof color variants: roof faces point into the default roof strip. The code moves their texture coordinates to another strip for each building (`Roof` in `src/cage.rs`).

## Roads and ground

- `src/roads.rs`: road graph (nodes and edges with a kind: road, track, desire path), Catmull-Rom curves, ribbon meshes with texture coordinates along the distance, soft-edged ribbons, and junction polygons where three or more roads meet.
- `src/ground.rs`: "painted" ground. A coarse wear map (soft stamps along tracks and desire paths, with noise) blends grass into dirt in one baked image. This is a CPU stand-in for a ground shader.
- `assets/textures/retro`: Kenney "Retro Textures Fantasy" (CC0). `assets/textures/toy`: made by `tools/make_ground_textures.py`.

## Grab3D textures

`assets/textures/cozy` has base color maps from the Grab3D cozy collection (CC0, procedural, https://grab3d.com/textures/). `src/building_materials.rs` maps them onto the fantasy-kit material names (stones, stonesPainted, bricks, planks, roof) with a scale for each, and tints plaster walls and roofs differently for each building.
