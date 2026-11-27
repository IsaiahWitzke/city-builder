# Roads and Transport

**Status:** Decided for the road model, deliveries, ownership, and maintenance. Speeds, track formation, tolls, junctions, removal, and the delivery fee formula are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 4.2 (Roads are lines, Desire paths, Building and road rules, Open questions), 7.2, 13.2, 14 (Logistics, City Building), and 16.2.
**Technology:** [road-network](../../tech/road-network/README.md), [pathfinding-and-agents](../../tech/pathfinding-and-agents/README.md).
**Visual:** [roads-and-terrain](../visual/roads-and-terrain/README.md).
**UI:** [build-and-roads](../ui/build-and-roads/README.md).

## Purpose

Define how people and carts move through the city, how roads form and change, and why roads matter economically.

## Decisions

### Roads are lines

- Roads, tracks, and desire paths are lines with nodes. Buildings snap to them, and intersections are well defined.
- Players can draw new roads anywhere on free land, as in Cities: Skylines.
- Players can upgrade a desire path or a track to a road.
- Players can edit their own roads: add a node in the middle of a line and move it. For example, a player can bend a road to make space for a building.

### Desire paths and tracks

- Carts and people can leave the road network and travel across open ground.
- A cart or person leaves and rejoins the network at the points that give the lowest total cost. These points can be in the middle of a road.
- Nearby trips merge into the same candidate line, so traffic accumulates on it.
- When enough traffic uses a candidate line, it becomes a desire path, and then a track. A track joins the network at new nodes where necessary.
- Unused tracks decay and disappear.
- The traffic of people forms desire paths in the same way as the traffic of carts.
- Inspiration: the active walker model of trail formation (Helbing, Keltsch and Molnár, "Modelling the evolution of human trail systems", Nature, 1997).

### Deliveries

- **The seller delivers.** A worker of the selling business takes the goods to the buyer with a cart, and returns. This is what players expect from online shopping: the order comes to the buyer, and the buyer pays for the delivery.
- **The buyer pays a delivery fee** that grows with the travel time from the seller to the buyer.
- **Carriers come from the seller's workers.** Delivering is one of the roles of a business. The business puts workers on it automatically, and the player can set a minimum number of delivery workers (see role targets in [businesses](../businesses/README.md)).
- **A worker can do only a limited number of trips in a day.** Customers far away need more delivery workers, so fewer workers produce.
- **Effect:** distance between businesses in a supply chain costs money (the delivery fee) and production (workers on the road). This gives families a reason to place their supply chains close together and to build roads.
- Carts and people choose the route with the lowest travel time.
- Open ground is slowest. Desire paths and tracks are faster. Roads that players build are fastest. A faster route gives more trips in a day and a lower delivery fee.
- **People collect their goods themselves** (see [population](../population/README.md)). Sellers do not deliver to people.
- **Changed from the exploration:** the exploration had a constant money cost for each unit of travel time, paid by the buying business, with no limit on trips. The delivery fee and the trip limit replace it.

### Later: carter businesses

- Historically, carriers were often independent: towns had porters and carters, and Italy had *vetturali*. Whoever had the obligation in the contract hired them.
- Later idea: a carter business that other businesses can hire for deliveries instead of their own workers. A family can specialize in logistics.

### Road construction, ownership, and maintenance

- Building or upgrading a road works like a construction site (see [businesses](../businesses/README.md)): it buys goods through the trade preference system, carts deliver them, and the family also pays money for labor.
- The family that builds or upgrades a road owns it.
- The owner pays a monthly maintenance cost that depends on the length of the road, like the land tax for buildings.
- If the owner stops paying, the road decays to a track, and other families can build over it again.
- A family cannot build over, or edit, a road that another family maintains.
- When a family moves a road, buildings that snapped to it stay where they are. New desire paths form between them and the moved road.
- Roads under construction have construction stages.

### Road spam

- A family could build roads over the best locations to block its rivals.
- V0 approach: monthly road maintenance makes road spam expensive. Revisit if playtests show that this is not enough.
- Rejected for now: a family pays a large price to move or delete a rival's road. A rich family could then delete all the roads of its rivals.

### Congestion

- Not in V0. Carts and people never slow each other down.
- Later option: soft congestion. A busy road becomes slower over several in-game days, and wider or paved roads carry more traffic. Carts never block each other completely.

## Proposals

### Road tiers and speeds

**Proposed.** Relative speeds in V0:
- Open ground: 1.0×.
- Desire path: 1.25×.
- Track: 1.5×.
- Road: 2.0×.

V0 has one tier of built road. A paved road tier comes later, together with congestion. Playtests decide the values.

**Reasons:** each step is large enough for the player to see the effect on travel time.

### Track formation and decay

**Proposed.**
- Each line segment has a traffic value: an average of trips per in-game day over the last few days.
- Above threshold A, a desire path is visible.
- Above threshold B for several days, the desire path becomes a track.
- Below threshold C for several days, a track becomes a desire path again, and then grass.
- The thresholds for growth are higher than the thresholds for decay, so paths do not flicker.

### No owner for formed paths

**Proposed.** Desire paths and tracks have no owner. The initial dirt road is a track with no owner (see [initial-map](../initial-map/README.md)). Any family can upgrade a track and then owns the road.

### Free use of roads

**Proposed.** All families, people, and the external merchant use all roads for free. There are no tolls in V0.

**Reasons:** simple. It also creates an interesting tension: a road that a family builds and pays for also helps its rivals.

**Alternatives:** tolls on roads that a family owns. This can come later as a political privilege (see [politics-and-rivalry](../politics-and-rivalry/README.md)).

### Junctions with rival roads

**Proposed.** A family can connect its road to a rival's road, or cross it. The junction node is added automatically and does not count as an edit of the rival's road.

**Reasons:** without this rule, a rival road could cut off an area.

### Removal of own roads

**Proposed.** A family can remove its own road at no cost. The road becomes a track. If nobody uses it, it decays.

### Delivery fee

**Proposed.**
- The fee for one order = the round-trip time × the seller's wage cost for that time × a small margin.
- The game calculates the fee automatically. The buyer sees the delivered price: the price of the goods plus the delivery fee.
- The fee is revenue for the seller. It pays the wages of the delivery workers.

**Reasons:** the fee follows the real cost of the delivery, so a seller does not lose money on far customers, and the buyer sees the cost of distance directly.

**Alternatives:** a fixed fee for each minute of travel for the whole game (simpler, but it ignores wages); a fee that the seller sets manually.

### Allocation of delivery workers

**Proposed.** The automatic role assignment (see [businesses](../businesses/README.md)) puts enough workers on delivering for the orders that wait. Accepted orders come first, so a business never refuses an accepted order because all its workers produce. The assignment can change during the day. A role target that the player sets is filled first.

**Reasons:** automatic by default, with control for players who want it. The player sees the effect in the building panel: each worker by name, with the current role.

## Open questions

- Can roads be curves, or only straight segments with nodes? See [road-network](../../tech/road-network/README.md).
- Do roads have different widths?
- Bridges and other public infrastructure: see [politics-and-rivalry](../politics-and-rivalry/README.md).
- How important is distance to the profit of a business? Tune in playtests with cart capacity and travel speeds.
