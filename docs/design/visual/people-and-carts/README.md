# People and Carts Appearance

**Status:** Preferred: candidate B (rigid toy figures, "meeples"), after prototype 2. The figures need more iteration.
**Parent:** [Visual Design](../README.md).
**Game design:** [population](../../population/README.md), [trade](../../trade/README.md).
**Technology:** [rendering](../../../tech/rendering/README.md), [pathfinding-and-agents](../../../tech/pathfinding-and-agents/README.md).

## Purpose

Describe how people and carts look and move, so that the player can watch the daily flows of the city.

## Concept art

![Toy diorama people](references/toy-diorama-people.jpeg)

Observations:
- The figures are wooden toy figures with simple shapes. Short or no arms and legs, so a walk motion from the code (bob and tilt) looks correct.
- Occupation is visible from one hat, one apron, or one tool (baker, builder, farmer, fisher, guard).
- Cargo is visible as one prop: a basket, a sack, a log.
- The sheet also shows animals (sheep, cow, pig, cat). Animals are not in the game design yet.

## Decisions

- **A meeple shows its job, not a family.** The job item (hat, apron, or tool) shows the type of its current workplace. A meeple has no family color, because people choose their own jobs (see [population](../../population/README.md)): when a family's business closes, its workers can go to work for a rival family.
- **Cart pullers are delivery workers.** A worker of the selling business pulls the cart and returns afterwards (see [trade](../../trade/README.md)). That worker is away from work during the trip.
- **Some work is visible.** At some workplaces the worker stays outside and works, for example the sawyer at the saw trestle and the baker at the oven. Other workers go in at the door and disappear.
- **Buildings show that they work.** For example, smoke rises from the bakery oven, and wood is cut at the sawmill.

## Requirements

- The player sees individual people walk from home to work, to the bakery, and back home (see [population](../../population/README.md)).
- The player sees carts move goods between businesses (see [trade](../../trade/README.md)).
- Hundreds of people and tens of carts can be on the streets at the same time.
- The player can see what a person or a cart carries (for example, bread or timber).
- The player can rotate the camera freely.
- No animator: the walk motion must not need a skeleton or hand-made 3D animation.
- Good performance on phones and in browsers.

## Candidates for people

### A. 2D walk sprites (billboards), Don't Starve style

- The sprite always faces the camera.
- The game selects the sprite direction from the walk direction and the camera direction.
- With free rotation, each sprite needs 8 directions: approximately 32–48 frames for one walk cycle, drawn one time.
- Occupations use color changes or hats.

### B. Rigid toy figures (board-game pieces)

- One or two simple 3D models. No skeleton and no drawn frames.
- The code makes the walk motion: the figure bobs up and down and tilts from side to side.
- Free rotation has no extra cost.
- Occupations use colors or small props (hat, apron).

## Carts

- A cart is a rigid 3D box with wheels that turn. Optionally, a person or an animal pulls it, with the same technique as people.
- Cargo is a stack of simple shapes on the cart (cylinders for logs, boxes for sacks), or an icon.

## Cargo that people carry

- A small icon or prop on the head, on the back, or in the hand.

## Zoom levels

- **Near:** full detail: walk motion, cargo, occupation.
- **Medium:** figures without cargo details.
- **Far:** dots or short lines, so the player still sees the flows and the quantity of traffic.

## Prototype findings

From prototype 2 (`prototypes/prefabs`):
- **Preferred: the meeples** (candidate B). Each one is a tapered body, a head, and one job item (hat, apron, or tool), made in code. They bob and tilt when they walk.
- Compared with Kenney "Mini Characters" (rigged, with a walk animation). The meeples are the direction to develop.
- Carts were handcarts that a person pulls, with the cargo visible on the cart.

## Open questions

- Does an animal or a person pull a cart, or does the cart move alone like a toy? (Prototype 2 used a person.)
- Do carts show the family of the selling business (for example a family color on the cart)?
- How many people and carts must the game show at the same time on a phone?
- Which jobs work visibly outside, and which go inside?
