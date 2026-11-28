# UI Design

**Status:** Proposed. The mockups are first ideas, not final layouts.
**Parent:** [Game Design](../README.md).
**Game design:** [player-actions](../player-actions/README.md), [businesses](../businesses/README.md), [trade](../trade/README.md), [families](../families/README.md).
**Technology:** [tech/ui](../../tech/ui/README.md).
**Mockup:** [mockup.html](mockup.html) (HUD, multiplayer pause, AI takeover). Open it in a browser.

## Purpose

Define the screens and panels of the game, the data that each one shows, and the actions that the player can do. This is the game design view. The technical design is in [tech/ui](../../tech/ui/README.md).

## Mockups

- Each panel folder has a `README.md` (requirements) and a `mockup.html` (wireframe).
- All mockups use [mockups.css](mockups.css).
- The mockups are low-fidelity wireframes, because the art style is still open ([art-style](../visual/art-style/README.md)).
- The mockups show desktop only. Phone layouts come later.
- Money is in generic coins. The mockups show a small coin icon after each amount.
- Visual direction options (more gamey than the wireframes): [art-direction](art-direction/README.md).

## Principles

- The city is the main screen. Panels open on top of the city and do not hide all of it.
- Automation must not hide the simulation (see [businesses](../businesses/README.md)). Each automatic decision shows its reason. For example, the UI shows why a business selected a supplier.
- When the player changes a value, the UI shows the effect on cost or profit.
- Each action in the UI is one command from the action catalog in [player-actions](../player-actions/README.md). If the server refuses a command, the UI shows the reason.
- Singleplayer and multiplayer use the same UI. Multiplayer adds the pause state and player status.

## Screen map

- City view with HUD (this document).
  - Build menu, building placement, and road tools: [build-and-roads](build-and-roads/README.md).
  - Building inspection: [building-inspection](building-inspection/README.md).
  - Supplier selection, sales prices, and trade policies: [trade-preferences](trade-preferences/README.md).
  - Business list and profit and loss: [finances](finances/README.md).
  - Families: [family-overview](family-overview/README.md).
  - Purchase and sale of businesses: [business-market](business-market/README.md).
  - Goods overview: all sellers and prices for each good, and imports and exports. **Proposed** in [player-actions](../player-actions/README.md). It opens from the Market button.
  - Map modes (icons at the bottom right): [map-modes](../visual/map-modes/README.md).

## HUD

- **Menu icon:** top left. Opens save, load, settings, and quit.
- **Top bar:** family name and color, treasury, monthly net income, in-game date, game speed (pause, slow, medium, fast). Any player can change the speed or pause for all players (see [time-and-pace](../time-and-pace/README.md)).
- **Notifications:** at the left side. The player clicks a notification to go to the building.
- **Toolbar:** bottom left. Opens the main panels: Build, Roads, Businesses, Families, Market.
- **Map mode icons:** bottom right. One icon for each map mode ([map-modes](../visual/map-modes/README.md)). The player clicks the active icon again to go back to the normal view.

## Multiplayer pause

Any player can pause and unpause, immediately. A banner shows who paused, and has a Resume button. A notification shows when another player changes the speed.

## AI takeover

When a player leaves, the AI controls that family. All players see a notification.

## Open questions

- Which events make notifications? How many does the HUD show at one time?
- Does the HUD show which players are online?
