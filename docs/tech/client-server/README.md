# Client–Server Architecture and Networking

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md), decisions 2.3, 2.5, 2.6.

## Purpose

Describe how clients and the server communicate in singleplayer and multiplayer.

## Scope

In scope:
- Transport interface (in-process channel, WebSocket).
- Message types: commands, replies, events, snapshots.
- Replication: initial snapshot, events, routes of carts and people.
- Connection, disconnection, and reconnection.
- Multiplayer pause.
- AI takeover when a player leaves, and return of control when the player comes back.
- Hosting (listen server or dedicated server).

Out of scope:
- The simulation rules ([simulation-core](../simulation-core/README.md)).
- AI decision logic ([ai-families](../ai-families/README.md)).

## Open questions

- Who hosts a multiplayer game?
- Serialization format (for example, postcard, bincode, protobuf, or MessagePack)?
- Pause rules: can any player resume? Is there a limit on the number of pauses or on pause duration?
- Can a player change the game speed in multiplayer? Who decides?
- Do we filter data for each player (hidden information)?
- Hundreds of people start their commutes at the same time each morning. Does the server send one route event for each person, or do clients calculate routes from the daily schedules?
- What happens to a player's commands when the connection drops?
- Is matchmaking or a lobby necessary, or only join by invite or code?
