# Building Inspection

**Status:** Proposed.
**Parent:** [UI Design](../README.md).
**Game design:** [businesses](../../businesses/README.md), [population](../../population/README.md), [roads-and-transport](../../roads-and-transport/README.md), [trade](../../trade/README.md), [initial-map](../../initial-map/README.md).
**Mockup:** [mockup.html](mockup.html).

## Purpose

The panel that opens when the player selects a building or a marker on the map. The player must understand what the building does and, for an own business, its economic performance.

## V0 buildings

- **Production businesses:** grain mill, bakery, sawmill, furniture workshop.
- **House.**
- **Construction site:** any building under construction.
- **Landmarks:** the lord's house and the town council house.
- **External merchant marker:** not a building, but a marker at the spawn point.

## Panels

### 1. Production business, own

One shared layout for the four production types. Tabs: Overview, Supply, Sales, Workers, Finances.

The Overview tab shows:
- Status and production as a percentage of capacity.
- **Inputs:** stock, capacity, current supplier, procurement mode, and carts on the way.
- **Outputs:** stock, capacity, and sales price, with the pricing mode.
- **Workers:** number, capacity, open jobs, and wage. A bar shows how many workers are in each role (see roles in [businesses](../../businesses/README.md)). The player does not hire workers directly: people choose their employer, so the player controls the wage (see [population](../../population/README.md)).
- **Deliveries on the road:** orders that the business's workers deliver now.
- **This month:** revenue (including delivery fees), expenses, and profit.

Actions: Automation, Sell business, Demolish.

Differences between types:
- **Grain mill and sawmill** deliver to businesses and construction sites, so some workers are on deliveries.
- **Bakery and furniture workshop** sell to people, who collect the goods themselves. In V0, all workers are in production roles (for example kneading and baking), and the panel shows people served instead of deliveries.

The other tabs:
- **Supply:** for each input, the procurement mode, the reorder level, and a table of candidate suppliers with price, travel time, delivery fee, preference, and effective cost. The selected supplier is marked, with the reason. Orders on the way. In V0, logs and grain have only one seller, the external merchant, so the mockup also shows a furniture workshop with several timber suppliers. Trade policies: [trade-preferences](../trade-preferences/README.md).
- **Sales:** for each output, the pricing mode (automatic, fixed, minimum), the price calculation (production cost + margin), the family price modifiers with an override, and the customers this month with units, price, travel time, orders, and delivery fees.
- **Workers:** filled and open jobs, the wage mode, wages of nearby businesses, workers in each role, delivery trips, and a list of workers by name with the current role, the lock setting (automatic, or locked into one role), home, walk to work, and mood (see [population](../../population/README.md)). Later: the number of workers at each rank, and the administration that each lock uses (see [families](../../families/README.md)). The current mockup does not show locks yet. The factory floor (option F in [art-direction](../art-direction/README.md)) shows them.
- **Finances:** revenue (sales and delivery fees received), expenses (inputs, delivery fees paid, wages, land tax), profit, and a 12-month chart. See also [finances](../finances/README.md).

Sell business: [business-market](../business-market/README.md).

### 2. Production business, rival

Only public data: owner, status, sales prices, wage, and open jobs (see the visibility proposal in [businesses](../../businesses/README.md)). It also shows your own trade with this business.

Actions: Offer to buy, Trade policy.

### 3. House, own

- Residents and capacity, and the number of people who look for a home nearby.
- Rent for each person, with the pricing mode.
- **Tenants:** where each tenant works, the walk to work, and job satisfaction. Low satisfaction warns that the tenant may move.
- This month: rent, land tax, profit.

Actions: Sell house, Demolish.

### 4. House, rival

Public data: residents, capacity, and rent. It also shows how many of your workers live there.

Action: Offer to buy.

### 5. Construction site

- Construction stage.
- Goods: delivered and needed quantities, supplier, and carts on the way.
- Cost: labor (money) and goods with delivery fees.
- A rival's construction site shows only the building type, the owner, and the stage.

Actions: Change supplier, Cancel construction.

### 6. Landmarks

The lord's house explains the land tax and shows your land tax this month. The town council house has no role in V0.

### 7. External merchant marker

The merchant's selling and buying price for each good, a note about delivery fees, and your trade with the merchant this month.

Action: Trade policy.

## Open questions

- Tabs, or one panel that scrolls?
- Does Demolish show the demolition cost and a confirmation?
- What happens when a family cancels a construction site? Does it get money or goods back?
- What does the Automation dialog contain? See the automation proposal in [businesses](../../businesses/README.md).
- Does the house panel name each person, or only number them?
- Can the player select a person or a cart to see the same information from the other side (for example, a cart's cargo and destination)?
