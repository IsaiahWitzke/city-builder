# Visual Design

**Status:** Skeleton. The main decision (2D isometric or 3D) is **Proposed**. Prototypes must confirm it.
**Parent:** [Game Design](../README.md).

This document records the large visual design decisions. Each sub-document describes one area in more detail. The game mechanics are in the other sub-documents of the [game design tree](../README.md). The technical design is in the [technical architecture](../../tech/README.md).

---

## 1. Main decision: 2D isometric or 3D

**Status:** Proposed. The prototypes in 1.6 must confirm it.

### 1.1 Constraints from the game design

- No grid. Buildings can have any position and any rotation (see [city-and-placement](../city-and-placement/README.md)).
- Building footprints deform into polygons with four to six sides (see [city-and-placement](../city-and-placement/README.md)).
- Roads are lines at any angle. Players can bend and edit them (see [roads-and-transport](../roads-and-transport/README.md)).
- Desire paths and tracks appear and disappear over time (see [roads-and-transport](../roads-and-transport/README.md)).
- The game generates buildings procedurally on their footprints (see [city-and-placement](../city-and-placement/README.md)). A building can have two or three storeys and an attic (see [building-generation](building-generation/README.md)), but a building cannot stand on top of another building.
- Many carts move on the map at the same time (see [trade](../trade/README.md)).
- People are simulated agents. The player sees individual people walk from home to work and to the bakery (see [population](../population/README.md)). There can be hundreds of people on the streets at the same time.
- The player can rotate the camera freely.
- The game must run on phones and in browsers.
- We have no animator and little time for art.

### 1.2 Why isometric city builders use a grid

The grid comes from the technique, not from the isometric view:
- A pre-drawn sprite has one fixed shape. It cannot become a five-sided footprint with a shared wall at any angle.
- Sprites have no depth, so the game must sort them to draw them in the correct order. A grid makes this sort easy.

Don't Starve has no grid for most objects because it is a 3D world: a flat 3D ground, a 3D camera, and 2D sprites that always face the camera (billboards). Octopath Traveler uses the same mix.

### 1.3 Options

- **A. 2D isometric, pre-drawn sprites.** Artists draw each building. This option needs fixed footprint shapes and fixed angles. It does not agree with free rotation or deforming footprints.
- **B. 2D isometric, generated sprites.** The game builds sprites from parts at runtime. Arbitrary polygons are difficult. Correct draw order of overlapping parts is difficult.
- **C. 3D geometry, fixed camera angle.** The game generates meshes. The camera has a fixed pitch and fixed rotation, so the view can look isometric.
- **D. 3D geometry, free camera rotation.** The same as C, but the player can rotate the camera.

### 1.4 Proposal

Option D, with these parts:

- **Buildings: 3D, generated like Townscaper.** Buildings do not stand on top of other buildings, so generation starts from the 2D footprint. The game fits one or two four-sided blocks into the footprint, puts wall and corner modules on the blocks, and adds storeys and a roof. A wall module can be a door, a window, a plain wall, or a shared wall. Each building has a door that faces the road or path that people use. Details: [building-generation](building-generation/README.md).
- **Art style: toy diorama.** Details and concept art: [art-style](art-style/README.md).
- **Roads, tracks, and terrain: 3D ground with textures.** Details: [roads-and-terrain](roads-and-terrain/README.md).
- **People and carts: cheap moving objects in the 3D scene.** People are 2D walk sprites (Don't Starve style) or rigid toy figures with a walk motion that the code makes. Carts are rigid boxes with turning wheels. Cargo is a small icon or prop. At far zoom, people and carts become dots. Details: [people-and-carts](people-and-carts/README.md).

**Reasons:**
- Only 3D geometry supports deforming footprints, procedural buildings, and free rotation together.
- A small set of modules makes all buildings, so the art work stays small.
- Neither people candidate needs an animator, and both are cheap to draw in large quantities.
- The simulation does not depend on the appearance. The simulation moves people and carts along routes, and the client only draws them.

**Rejected alternatives:**
- A and B: they do not support deforming footprints or free rotation.
- 3D people with skeletons and animation libraries (for example, Mixamo): the style does not match a toy or sketchy look, and hundreds of animated skeletons are expensive on phones and in browsers.

### 1.5 Evaluation criteria

- Supports free placement and deforming footprints.
- Supports procedural building generation.
- Supports free camera rotation.
- Shows hundreds of walking people and their cargo clearly.
- Performance on phones and in browsers.
- Readability on a small phone screen.
- Quantity of art work.
- Visual identity and appeal.

### 1.6 Prototypes

All three prototypes use the same small scene: a curved road, some desire paths, and a few buildings.

1. **Building generation.** Deform footprints with 4, 5, and 6 sides next to a curved road. Generate walls, doors, and roofs from approximately 5 modules. Does it look good from all camera directions?
2. **People and carts.** Move 200–500 people and 50 carts along roads and desire paths. Compare 2D walk sprites with rigid toy figures, at near, medium, and far zoom, while the camera rotates. Can the player follow the flows and see the cargo? What is the frame rate on a phone and in a browser?
3. **Style.** Render the scene with flat shading, and then with outlines, hand-painted textures, and a paper texture. Can we get a drawn look with little art work?

The results also help to choose the engine ([tech decision 2.2](../../tech/README.md)).

Prototype setup (decided):
- **Code:** throwaway, but in a stack that is feasible for the final game: Rust and Bevy.
- **Location:** `prototypes/` in this repository. Each prototype is a separate Cargo project.
- **Modules for prototype 1:** the Kenney "Modular Buildings" pack (CC0, https://kenney.nl/assets/modular-buildings). Its wall and roof pieces fill exactly one 1 × 1 cell, so cage deformation works with no changes. A test showed that a curved row of conjoined houses with one continuous gable roof looks convincing. The pack has a modern style, so it is only for testing the pipeline. Medieval modules with the same cell size replace it later.
- **Texturing:** one palette texture (the `colormap.png` of the pack), as in Townscaper.

### 1.7 References

Townscaper, Don't Starve, Octopath Traveler, Manor Lords, Anno, Foundation, Cities: Skylines, Age of Empires III, Islanders, Dorfromantik.

## 2. Sub-documents

- [building-generation](building-generation/README.md): building appearance, procedural generation, variation, randomization.
- [roads-and-terrain](roads-and-terrain/README.md): appearance of roads, tracks, desire paths, and terrain.
- [people-and-carts](people-and-carts/README.md): appearance and motion of people and carts, cargo, zoom levels.
- [camera-and-controls](camera-and-controls/README.md): camera movement and controls for mouse and touch.
- [map-modes](map-modes/README.md): overlays for family control, traffic, prices, and other data.
- [art-style](art-style/README.md): art style and color palette.
- [ui](../ui/README.md): screens and panels, with HTML wireframe mockups.

## 3. Open questions

- Can the player tilt the camera, or only rotate it?
- How close can the player zoom?
