# Art Style and Palette

**Status:** Proposed: toy diorama style.
**Parent:** [Visual Design](../README.md).

## Purpose

Describe the art style and the color palette of the game.

## Scope

In scope:
- Level of realism.
- Color palette for buildings, terrain, and family colors.
- Lighting, time of day, and seasons.
- Readability on small phone screens.
- Style of UI elements, so that they agree with the map.

Out of scope:
- Building generation technique ([building-generation](../building-generation/README.md)).
- Appearance of people and carts ([people-and-carts](../people-and-carts/README.md)).

## Proposed style: toy diorama

![Toy diorama village](references/toy-diorama-village.jpeg)

Characteristics:
- Stylized low-poly shapes with soft, rounded edges. Not realistic.
- Warm, soft colors. Roofs have strong colors (yellow thatch, red tiles, blue slate). Walls are timber frame, plaster, and stone.
- Soft daylight, soft shadows, and a slight tilt-shift (miniature) look.
- People are wooden toy figures (see [people-and-carts](../people-and-carts/README.md)).
- Props make the city look alive: barrels, crates, log piles, fences, a well, trees, smoke from chimneys.
- Ground: cobblestones for roads, bare dirt for paths, grass for open ground.
- The map can be a diorama board with cut edges and water around it.

Reasons:
- Low-poly shapes with flat colors are cheap to render on phones and in browsers.
- The style hides simple geometry and simple motion. Toy figures do not need realistic animation.
- It agrees with modular building generation, as in Townscaper.

## Prototype findings

From prototype 2 (`prototypes/prefabs`):
- **Preferred now: Kenney "Fantasy Town Kit" with flat colors.** It replaces the prototype 1 preference. Buildings, ground, and roads all use flat colors (CC0). With flat-color buildings, the flat-color people, carts, and props look consistent. With Retro Fantasy textures, they did not.
- Props must look medieval. Not accepted: the Kenney "Survival Kit" barrel, which looks modern. The Avramania wooden barrel replaces it.

From prototype 1 (`prototypes/building-generation`):
- Preferred at that time: Kenney retro textures for everything. Buildings used the Kenney "Retro Fantasy Kit" with its own textures, and the ground used the Kenney "Retro Textures Fantasy" pack. Both are CC0.
- Tried and not preferred: the recolored Kenney "Modular Buildings" palette, simple generated toy textures, and Grab3D "cozy" textures. The Grab3D textures looked worse in this scene, mainly because they mixed with the other styles.

The final art direction can still change when an artist joins the project.

## Open questions

- Do time of day and seasons change the appearance?
- How do family colors stay visible next to the strong roof colors? (For example, flags or signs instead of roof color.)
- Is the map border a diorama edge, or does the terrain continue to the horizon?
- How much tilt-shift blur is good for readability on a phone?
