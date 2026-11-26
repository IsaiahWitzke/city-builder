# UI Architecture

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md), decision 2.2.
**Design:** [design/ui](../../design/ui/README.md).

## Purpose

Describe how the client builds and updates the UI. The panels and their contents are in [design/ui](../../design/ui/README.md).

## Scope

In scope:
- UI framework.
- Data flow from the client state to the UI.
- Commands from the UI to the server.
- Input on mouse, keyboard, and touch.
- Layout for different screen sizes.
- Localization and accessibility.

Out of scope:
- Which panels exist and what they show ([design/ui](../../design/ui/README.md)).
- Camera controls ([camera-and-controls](../../design/visual/camera-and-controls/README.md)).

## Open questions

- Which UI framework? This depends on decision 2.2.
- Immediate-mode or retained-mode UI?
- Do we support localization from the start?
