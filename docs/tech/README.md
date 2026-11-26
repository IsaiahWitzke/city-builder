# Technical Architecture

**Status:** Skeleton. Each decision has a status: **Open** (no choice yet) or **Proposed** (a choice that needs approval).

This document records the large technical decisions. Each sub-document describes one system in more detail.

The game design is in [docs/design](../design/README.md).

---

## 1. Requirements from the design

These requirements come from the design documents. The technical decisions must satisfy them.

- **Platforms:** web, iOS, and Android. Desktop is an open question (see section 4).
- **Real-time simulation**, in the style of Anno (see [time-and-pace](../design/time-and-pace/README.md)).
- **Multiplayer:** all players see the same state. One central authority holds that state (see [families](../design/families/README.md)).
- **Pause:** any player can pause a multiplayer game (see [time-and-pace](../design/time-and-pace/README.md)).
- **Offline singleplayer:** one human player against many AI families, with no network connection (see [families](../design/families/README.md)).
- **No offline progression:** the simulation stops when no human player is connected (see [time-and-pace](../design/time-and-pace/README.md)).
- **AI takeover:** when a player leaves, the AI controls that family (see [families](../design/families/README.md)).
- **AI families use the same rules and actions as human families** (see [families](../design/families/README.md)).
- **Organic layout:** no grid, roads are lines, desire paths form from traffic, and building footprints deform into polygons (see [city-and-placement](../design/city-and-placement/README.md) and [roads-and-transport](../design/roads-and-transport/README.md)).
- **Physical logistics:** carts move goods along routes that pathfinding selects (see [trade](../design/trade/README.md) and [roads-and-transport](../design/roads-and-transport/README.md)).
- **Simulated people:** people walk between home, work, and businesses on a daily schedule, and carry goods (see [population](../design/population/README.md)). There can be hundreds of people on the streets at the same time.
- **Free camera rotation** (see [visual design](../design/visual/README.md)).

## 2. Decisions

### 2.1 Programming language

**Status:** Open.

Candidates: Rust, C#, TypeScript, GDScript, C++.

Criteria:
- It compiles to web (WASM or JavaScript), iOS, and Android.
- The simulation can run in a browser for offline web singleplayer.
- The client, the server, and the simulation can share code.
- Performance for many people, carts, and businesses.

### 2.2 Engine or framework

**Status:** Open. This decision depends on 2.1 and on the visual prototypes in [visual design](../design/visual/README.md). The prototypes use Bevy (Rust) to test whether it is feasible for the final game.

Candidates:
- Bevy (Rust).
- Godot, with GDScript, C#, or Rust (godot-rust).
- Custom renderer (for example, wgpu with egui).
- Web stack (Three.js, Babylon.js, or PixiJS) with Capacitor for mobile.
- Unity (included for comparison).

Criteria:
- Web and mobile export quality.
- Support for procedural meshes (see [building-generation](../design/visual/building-generation/README.md)).
- UI quality. The game has a large quantity of UI (building inspection, trade preferences, finances).
- Editor and tools.
- Stability of the API.

### 2.3 Client–server model

**Status:** Proposed.

**Proposal:** server-authoritative. The server runs the simulation. Clients send commands and receive state. In singleplayer, the server runs in the same process as the client, or in a Web Worker on the web.

**Reasons:**
- The design requires one central state (see [families](../design/families/README.md)).
- Singleplayer and multiplayer use the same code path.
- The server can filter data for each player, if the design adds hidden information.

**Alternatives:**
- Deterministic lockstep (all peers run the simulation and send only inputs). Rejected for now: all floating-point results must be identical on all platforms, and AI takeover and players who join late are more difficult.
- Peer-to-peer with no authority. Rejected: conflicts in shared state are difficult to resolve.

Details: [client-server](client-server/README.md).

### 2.4 Code structure

**Status:** Proposed. The exact form depends on 2.1.

**Proposal:** four modules (crates, packages, or assemblies):
- `protocol`: commands, events, and snapshot types.
- `sim`: the simulation. No network, file, or thread code. It compiles to every target, including web.
- `server`: hosts one `sim`, manages sessions, pause, AI takeover, and saves.
- `client`: rendering, input, and UI.

**Reason:** `sim` stays testable and portable. Singleplayer can include `sim` without network code.

### 2.5 Transport

**Status:** Proposed.

**Proposal:** WebSocket for multiplayer. An in-process channel for singleplayer. The game code uses one interface for both.

**Alternatives:** WebTransport (unreliable datagrams, less browser support), WebRTC (peer connections, more complex), HTTP request/response (no server push).

Details: [client-server](client-server/README.md).

### 2.6 Replication

**Status:** Proposed.

**Proposal:** the server sends one snapshot when a client connects. After that, it sends events. Carts and people are sent as routes (start time, path, speed), not as positions for each tick.

Details: [client-server](client-server/README.md).

### 2.7 Simulation time

**Status:** Proposed.

**Proposal:** a fixed simulation tick, independent of the render frame rate. Game speed changes the number of ticks each second. Pause stops the ticks.

Details: [simulation-core](simulation-core/README.md).

### 2.8 Rendering dimension (2D isometric or 3D)

**Status:** Proposed in [visual design](../design/visual/README.md): 3D geometry with free camera rotation. Buildings are generated like Townscaper. People and carts are 2D sprites or rigid toy figures. The prototypes must confirm it.

Details: [rendering](rendering/README.md).

### 2.9 Saves

**Status:** Open.

Details: [simulation-core](simulation-core/README.md).

## 3. Sub-documents

- [client-server](client-server/README.md): transport, replication, pause, AI takeover, hosting.
- [simulation-core](simulation-core/README.md): tick, game speed, pause, determinism, save and load.
- [rendering](rendering/README.md): camera, procedural meshes, level of detail, web and mobile limits.
- [building-placement](building-placement/README.md): footprints, snapping, polygon deformation, validity rules.
- [building-generation](building-generation/README.md): 3D building geometry from footprints, with the Townscaper technique.
- [road-network](road-network/README.md): road graph, road editing, desire paths, track formation and decay.
- [pathfinding-and-agents](pathfinding-and-agents/README.md): route cost, off-road travel, carts, people and their daily schedules.
- [ui](ui/README.md): UI framework, data flow, input on mouse and touch. The panels are in [design/ui](../design/ui/README.md).
- [ai-families](ai-families/README.md): AI decisions, AI takeover, performance with many AI families.
- [platforms](platforms/README.md): builds for web, iOS, Android, and desktop.

## 4. Open questions

- Do we support desktop (macOS, Windows, Linux) as a release platform, or only for development?
- Who hosts a multiplayer game: a player (listen server) or a dedicated server that we operate?
- Do players have hidden information (for example, rival finances)? If yes, the server must filter replication.
- What is the maximum number of human players in one city?
- What is the target city size (number of buildings, people, and carts)?
