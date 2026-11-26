# Platforms and Builds

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md).

## Purpose

Describe how we build and release the game for each platform.

## Scope

In scope:
- Targets: web, iOS, Android, and possibly desktop.
- Build tools and CI.
- Web limits: WASM threads, cross-origin isolation headers, memory, download size.
- Mobile limits: memory, battery, thermal throttling, app store rules.
- How singleplayer runs on each platform (in-process server, or Web Worker on the web).
- Hosting of the web build and the multiplayer server.

Out of scope:
- Engine choice ([Technical Architecture](../README.md), decision 2.2).

## Open questions

- Is desktop a release platform?
- Minimum supported devices and browsers?
- Maximum download size for the web build?
- App store distribution: iOS App Store, Google Play, or both? Web-only first?
