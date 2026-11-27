# UI Art Direction

**Status:** Open. Options for discussion.
**Parent:** [UI Design](../README.md).
**Prototype:** [options.html](options.html). Open it in a browser and switch between the options with the buttons at the top.

## Purpose

Select a visual direction for the UI. The UI must feel like a game, not like a spreadsheet simulation (for example, Victoria 3). Details must be available when the player wants them, but not visible all the time.

## Principle: three levels of detail

- **Level 0, the world:** no panel. Piles of goods, carts on roads, and icons above buildings.
- **Level 1, the card:** what opens when the player clicks a building. Icons, bars, and tokens, with few numbers.
- **Level 2, the ledger:** the full tables, opened with a "Ledger" button on each card.

## Options

All options show the same building (Riverside Sawmill) with the same numbers.

- **A. Recipe strip:** inputs, work, and outputs as a chain of large icons. Moving arrows while the building works.
- **B. Board-game card:** the building as a card with a picture, stock as tokens, and workers as meeples in "Produce", "Deliver", and "Open" slots.
- **C1. Day timeline (Gantt chart):** one lane for each worker from the start bell to the end bell, with production batches, loading, and trips.
- **C2. Live routes:** each delivery worker as a token on a road to its customer, so the player sees how far each one is.
- **D. In the world:** a very small card, and the information in the 3D scene.
- **E. Combined:** B for the glance, C1 when the player opens "Deliver", the ledger for the numbers, and D in the world.
- **F. Factory floor:** a floor plan (log yard, saw floor, timber yard) with every worker as a named circle at its station, and delivery workers on road lanes. The sawmill assigns roles automatically. The prototype also shows locks and skill stars for each worker. Role targets now replace locks, and skill is shown as numbers for the workforce (see [businesses](../../businesses/README.md) and [population](../../population/README.md)).

## Feedback so far

- **Decided:** the building panel shows every worker individually, by name and with the current role, for example "Tom bakes, Jeff delivers".
- **Preferred:** option F, a floor plan of the business with every worker at its station. The lock in option F is replaced by role targets (see [businesses](../../businesses/README.md)).
- **Liked:** option C1, the day timeline for each worker.

## Open questions

- Which option, or which mix?
- Does each business type need its own floor plan, or can a shared template (input yard, work floor, output yard) serve all types?
- Does the timeline show each production worker, or one shared lane for all production workers?
- Does the live route view (C2) belong in the panel, or only in the 3D world?
