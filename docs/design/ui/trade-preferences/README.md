# Trade Preferences, Supply, and Sales

**Status:** Proposed.
**Parent:** [UI Design](../README.md).
**Game design:** [trade](../../trade/README.md).
**Mockup:** [mockup.html](mockup.html).

## Purpose

Let the player control how businesses buy and sell, at family level and at business level.

## Family trade policies

A panel with three tabs:
- **Selling:** a price modifier for each family. A default modifier applies to families with no entry. Example: +0 coins for a friend, +100 coins for a rival. Prices for each family are Proposed in [trade](../../trade/README.md).
- **Buying:** a preference for each family, as a percentage. A favored family's offers look cheaper to your businesses. An avoided family's offers look more expensive.
- **Blocked:** families that your businesses never trade with.

## Supply tab (business level)

For each input:
- Procurement mode: automatic or manual (see [trade](../../trade/README.md)).
- Automatic: the time of the next supplier review (every five in-game days).
- A table of candidate suppliers: price, travel time, delivery fee, family preference, effective cost. The selected supplier is marked.
- A reason for the selection, for example "lowest effective cost after your preferences".
- Override of the family policy for this business.

## Sales tab (business level)

For each output:
- Pricing mode: fixed price or minimum price (see [trade](../../trade/README.md)).
- Customers this month, with quantity and the price after the family modifier.

## Effective cost

The seller delivers, and the buyer pays a delivery fee that grows with the travel time (see [roads-and-transport](../../roads-and-transport/README.md)). The complete Supply and Sales tabs, with delivery fees, are in the [building-inspection mockup](../building-inspection/mockup.html).

The formula is Proposed in [trade](../../trade/README.md): effective cost = (price + delivery fee) × (1 − preference). A preference of +20% gives × 0.8. A preference of −50% gives × 1.5.

## Open questions

- Is the effective-cost formula correct, or does the preference apply differently?
- If the proposal for prices for each family in [trade](../../trade/README.md) is rejected, remove the Selling tab.
- How does a minimum price combine with a family price modifier?
- Is the modifier set for each good, or one value for all goods?
- Can the player see why a rival does not buy from them?
