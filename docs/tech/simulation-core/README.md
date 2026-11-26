# Simulation Core

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md), decisions 2.4, 2.7, 2.9.

## Purpose

Describe the structure of the simulation: data model, tick, game speed, pause, and saves.

Draft math of the economy, and the plan for a Python prototype: [economy-math.md](economy-math.md).

## Scope

In scope:
- Data model for families, businesses, people, buildings, roads, and carts.
- Fixed tick and the relation between ticks and in-game time.
- Game speed and pause.
- Command processing (commands from humans and from AI families).
- Determinism requirements.
- Save and load.
- Portability: the simulation runs natively and in a browser.

Out of scope:
- Networking ([client-server](../client-server/README.md)).
- Pathfinding details ([pathfinding-and-agents](../pathfinding-and-agents/README.md)).

## Open questions

- Tick rate?
- How many real seconds is one in-game day at normal speed?
- Do different systems update at different rates (for example, carts and people each tick, procurement every five in-game days)?
- ECS or another data model?
- Must the simulation be deterministic (for replays, tests, or debugging)?
- Save format, and compatibility of old saves with new versions?
- Where do saves go on each platform (file system, IndexedDB, cloud)?
