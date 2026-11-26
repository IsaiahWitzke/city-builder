# Trade

**Status:** Decided for trade preferences, procurement, automatic pricing, offer discovery, deliveries by the seller, and the V0 external merchant. Prices for each family, the effective cost formula, minimum prices, orders, carts, and external merchant prices are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 2.1, 7.1, 7.3, 7.5, and 14 (Economy, Multiplayer).
**UI:** [trade-preferences](../ui/trade-preferences/README.md).

## Purpose

Define how businesses and people choose trade partners, how prices form, how goods are delivered, and how the city trades with the outside world.

## Decisions

### No central market price

- There is no single market price for a good. Each business sets its own prices and chooses its own trade partners.
- There is no central clearinghouse. Trade occurs directly between businesses.
- Supply chains emerge from the decisions of businesses and the trade preferences of their families.
- References: the stock-based price adjustment is similar to Patrician and Port Royale. Victoria 3 uses one central price for each market, which this design rejects.

### How a buyer chooses

- A business evaluates potential partners when it buys inputs or sells outputs. People use the same evaluation when they buy goods (see [population](../population/README.md)).
- The evaluation uses:
  - The price.
  - The delivery fee, which grows with the travel time of the fastest route (see [roads-and-transport](../roads-and-transport/README.md)). People instead consider their own walking time.
  - Family-level trade preferences.
  - Business-level preferences and restrictions.
  - Availability and reliability of the partner.

### Procurement

- **Automatic (default):** a business reviews its suppliers at regular intervals (every 5 in-game days) and can switch to a better supplier.
- **Manual:** the player assigns a supplier for each input. The business keeps that supplier until the player changes it, even if the supplier becomes unavailable.

### Sales pricing

- **Automatic (default), cost-plus:** price = production cost (inputs, wages, and land tax) + a margin that the player sets.
- **Automatic margin adjustment:** the margin decreases when unsold stock accumulates, and increases when the business sells out.
- **Manual:** the player sets a fixed price or a minimum price.
- Sales pricing is independent of procurement.

### Trade preferences

- **Family-wide policies:** favor or disfavor the businesses of particular families, for all businesses of the family.
- **Business-specific policies:** override family policies for one business.
- **Restrictions:** prohibit trade between particular businesses, or limit trade to selected partners.

### Offer discovery

- **V0: full information.** Each buyer sees the current price of every seller in the city.
- Later: limited information, for example only nearby sellers or sellers that the buyer used before.

### Physical delivery

Trade is physical. The seller delivers (see [roads-and-transport](../roads-and-transport/README.md)). For example:
1. A buyer needs timber.
2. The buyer selects a supplier, automatically or manually, with its trade preferences.
3. The supplier takes timber from its stock.
4. A delivery worker of the supplier leaves with a cart.
5. The cart travels through the city.
6. The timber arrives at the buyer. The buyer pays the price and the delivery fee.
7. The delivery worker returns to the supplier.
8. The buyer uses the timber.

People are the exception: a person walks to the seller and carries the goods home (see [population](../population/README.md)).

The player sees trade happen and sees the results of business decisions.

### External merchant (V0)

- One simple external merchant: a business owned by an external AI family.
- It buys any surplus goods at a low price and sells goods at a high price.
- Its prices are always worse than the prices of a working local economy, because goods must travel to and from other towns.
- It is a price floor and a price ceiling, so a production chain does not stop completely when a local buyer or supplier is missing.
- In V0, it is the only seller of grain and logs (see [economy](../economy/README.md)).
- Families trade with it through the normal trade preference system.
- Its carts enter and leave at the spawn point at the end of the dirt road (see [initial-map](../initial-map/README.md)). They use the same pathfinding as other carts, so a family can upgrade that road.
- There is no city gate in V0. "External merchant" is only a term.

## Proposals

### Prices for each family

**Proposed.** Yes. A seller can set a price modifier for each family (extra coins for each unit), and a default modifier for all other families. The modifier is added to the base price, automatic or manual.

**Reasons:** this was the original idea in the exploration (a small markup for an ally, a large markup for a rival). It is the selling side of the buying preferences, and it gives families a clear tool for rivalry.

**Alternatives:** one price for all buyers (simpler); block lists only.

### Effective cost

**Proposed.**
- Effective cost = (price + delivery fee) × (1 − preference).
- A buying preference is a percentage for each family, from −90% to +50%. +20% makes offers look 20% cheaper. −50% makes them look 50% more expensive.
- A blocked family is never selected.

### Fixed and minimum prices

**Proposed.**
- **Fixed:** the price does not change.
- **Minimum:** automatic pricing, but the price never goes below the minimum.

**Reasons:** buyers see posted prices, so a "minimum acceptable price" makes sense only as a floor for automatic pricing.

### Orders and stock allocation

**Proposed.**
- A buyer orders when its stock of an input falls below the reorder level (see [businesses](../businesses/README.md)).
- One order is one cart load (for example 10 units).
- A seller fills orders in the order that they arrive, and delivers them with its own workers. When a seller sells out, its automatic margin increases.

### Carts

**Proposed.**
- In V0, carts are not assets. Each delivery worker uses a cart at no cost.
- The limit is the number of workers, not the number of carts (see [roads-and-transport](../roads-and-transport/README.md)).

**Reasons:** simple. Deliveries already cost workers and time.

**Alternatives:** carts as assets that families buy and maintain (later).

### Switching suppliers

**Proposed.** Automatic procurement switches only when the new supplier's effective cost is at least 5% lower.

**Reasons:** prevents a business from switching back and forth between almost equal suppliers.

### People and preferences

**Proposed.** People have no family preferences in V0. They choose sellers by price and walking time only.

### External merchant prices

**Proposed.**
- It buys at 50% of the reference price and sells at 200% of the reference price (see [economy](../economy/README.md)).
- Its stock, its demand, and its delivery capacity have no limit.
- When it sells, it delivers from the spawn point and charges the delivery fee for that distance, so a local supplier is often cheaper even at the same price.
- When a local business sells surplus to it, the local business delivers to the spawn point, so export is expensive.

### Margin adjustment

**Proposed.** The margin decreases a little each day while unsold stock is above 80% of storage, and increases a little each day while the business is sold out. Playtests decide the rates.

## Not in V0

- **Trade agreements between families** that affect the preference system and other systems.
- **Full external trade:** import, export, long-term relations and exclusive arrangements with merchant families in neighboring towns. These relations stay abstract: other towns are not simulated.

## Open questions

- When information becomes limited, how does a business find new sellers?
- How do trade agreements interact with automatic procurement?
