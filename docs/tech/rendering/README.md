# Rendering

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md), decision 2.8.

## Purpose

Describe how the client draws the city.

## Scope

In scope:
- Camera and projection.
- Generation of building, road, and terrain geometry or sprites at runtime.
- Level of detail and culling.
- Drawing hundreds of people and carts efficiently (for example, instancing).
- People and carts as 2D sprites that face the camera, or as rigid toy figures (see [people-and-carts](../../design/visual/people-and-carts/README.md)). For sprites: selection of the sprite direction from the walk direction and the camera direction.
- Procedural walk motion (bob and tilt) and carried cargo.
- Level of detail for people and carts: dots at far zoom.
- Overlays for map modes.
- Performance budgets for web and mobile.

Out of scope:
- Visual design decisions ([visual design](../../design/visual/README.md)).
- Placement rules ([building-placement](../building-placement/README.md)).

## Open questions

- Proposed: 3D geometry with free camera rotation (see [visual design](../../design/visual/README.md)). The prototypes must confirm it.
- 2D walk sprites or rigid toy figures for people?
- Which graphics API on each platform (WebGPU, WebGL2, Metal, Vulkan)?
- Proposed: the client generates building geometry (see [building-generation](../building-generation/README.md), 4.4).
- Performance targets: frame rate, draw calls, and memory on a low-end phone?
- Lighting and shadows: real-time or baked?
