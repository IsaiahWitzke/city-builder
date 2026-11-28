# AI Families

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md).
**Design:** [families](../../design/families/README.md), [businesses](../../design/businesses/README.md), [player-actions](../../design/player-actions/README.md) (the actions, and the same information as a human family).

## Purpose

Describe how AI-controlled families make decisions.

## Scope

In scope:
- AI decision model: construction, procurement, pricing, roads, purchase and sale of businesses.
- AI uses the same commands as human players.
- AI takeover of a human family, and return of control.
- Difficulty and personality settings.
- Performance with many AI families in singleplayer.

Out of scope:
- Business automation for human families (see [businesses](../../design/businesses/README.md)). It can share code with the AI.

## Open questions

- Decision technique (for example, utility AI, behavior trees, or goal-oriented planning)?
- How often does each AI family make decisions?
- Do AI families have personalities (for example, aggressive or cooperative)?
- When the AI takes over a human family, does it keep the player's settings?
- How many AI families must singleplayer support?
