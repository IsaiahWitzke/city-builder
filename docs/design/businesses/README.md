# Businesses

**Status:** Decided for ownership, construction, land tax, the business market as a core mechanic, worker roles with locks, and automation as a safe baseline. Land tax amount, production model, roles for each type, automatic role assignment, levels of control (V1), construction goods, demolition, market rules, visibility, automation, and businesses that merge are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 5, 8.2, 13, and 14 (Multiplayer, Logistics).
**UI:** [building-inspection](../ui/building-inspection/README.md), [finances](../ui/finances/README.md), [business-market](../ui/business-market/README.md), [build-and-roads](../ui/build-and-roads/README.md).

## Purpose

Define what a business is, how families construct, operate, buy, sell, and demolish businesses, and what they cost.

## Decisions

### What a business is

- Families own individual businesses and buildings, not entire industries.
- Each business is an independently simulated economic entity with:
  - **Owner:** the family that owns it.
  - **Building type:** mill, bakery, house, workshop, and so on.
  - **Workers:** the people who work there.
  - **Inputs, outputs, and inventory.**
  - **Production capacity.**
  - **Suppliers and customers:** businesses or people.
  - **Finances:** revenue and expenses.
- Businesses operate continuously: workers arrive, production takes place, goods accumulate, and deliveries leave.
- The player can inspect each building and understand its economic performance.
- **V0 business types:** farm, grain mill, bakery, lumber camp, sawmill, furniture workshop, and house (see [population](../population/README.md)). Each production chain has a raw material building, a processing building, and a final product building (see [economy](../economy/README.md)).

### Expansion

- **Construct:** place a building on free land (see [city-and-placement](../city-and-placement/README.md)), pay the construction cost, set a wage, get inputs, and start production.
- **Acquire:** buy a business from another family, human or AI. A family can buy a struggling business, or enter an industry without construction.
- **The business market is a core mechanic.** A business that loses money for one family can make money for another family, for example because it is closer to that family's other businesses.

### Construction cost

- A one-time cost with two parts:
  - **Goods:** the construction site works like a temporary business. Its inputs are goods, which it buys through the trade preference system (see [trade](../trade/README.md)). Carts deliver them. The building is complete when all inputs have arrived.
  - **Money:** the family also pays money for labor.
- The building shows construction stages while the goods arrive (see [city-and-placement](../city-and-placement/README.md)).

### Land tax and ownership

- The owner pays a monthly land tax to the lord for each building.
- Families own buildings, not land. They buy and sell the building together with the business in it.
- The land tax gives families a reason to keep buildings profitable. An unprofitable building still costs land tax, so the owner must make it profitable, sell it, or demolish it.
- Demolition costs money.

### Automation

- Granular management is available, but repetitive management can be automated.
- Automation reduces micromanagement without hiding the simulation.
- Supplier and customer selection uses the trade preference system (see [trade](../trade/README.md)).
- **Automation is a safe baseline.** A business on automation is less efficient than a business that the family controls well. It can lose money in a bad market, but its own decisions never cause a collapse (for example, production that stops because nobody orders inputs).
- From V1, manual control costs administration (see [families](../families/README.md)).

### Storage

- In V0, each business stores its own inputs and outputs. Goods go directly from seller to buyer.

### Roles inside a business

**Decided for V0.**
- Each business type has its own roles. For example, a bakery has kneading, baking, and delivering, and a sawmill has sawing and delivering.
- Each worker has one role at a time.
- **Automatic by default:** the business puts each worker on the role that it needs most. Examples:
  - Logs pile up in the sawmill's input: more workers saw.
  - Timber piles up in the output and orders wait: more workers deliver.
- **Locks:** the player can lock a worker into one role. A locked worker keeps that role. The automatic assignment works around the locked workers.
- Most players leave the assignment automatic. Locks are optional.
- From V1, each lock is a business override and uses administration (see [families](../families/README.md)).
- Delivering is one of the roles (see [roads-and-transport](../roads-and-transport/README.md)).
- The building panel shows every worker by name and with the current role (see [art-direction](../ui/art-direction/README.md)).

## Proposals

### Production model

**Proposed.**
- Each building type has a recipe (inputs → outputs for each production cycle), a number of jobs, and a storage capacity for each good.
- The business assigns its workers to roles (see "Roles inside a business").
- The production rate is proportional to the workers in production roles, and production happens only during the working day (see [time-and-pace](../time-and-pace/README.md)).
- Production stops when an input is missing or when the output storage is full.

Example recipes for V0 (the numbers are illustrative only):
- Farm: no input good; grain from its wheat fields.
- Lumber camp: no input good; logs from the trees of the forest near it.
- Grain mill: 1 grain → 1 flour.
- Bakery: 1 flour → 4 bread.
- Sawmill: 1 log → 2 timber.
- Furniture workshop: 3 timber → 1 furniture.

### Roles for each V0 business type

**Proposed.** The names are illustrative.
- **Farm:** sowing, harvesting, delivering.
- **Lumber camp:** felling, delivering.
- **Grain mill:** milling, delivering.
- **Bakery:** kneading, baking, delivering.
- **Sawmill:** sawing, delivering.
- **Furniture workshop:** carpentry, delivering.

In V0, the bakery and the furniture workshop sell only to people, who collect their goods themselves (see [population](../population/README.md)). Their delivering role becomes active in V1, when shops buy from them.

### Automatic role assignment

**Proposed.**
- The business reviews its roles several times each working day.
- Production roles get workers in proportion to the inputs that are available and the free space in the output storage.
- When a business has several production steps (for example kneading and baking), the stock between the steps balances them: much dough means more bakers.
- Delivering gets enough workers for the orders that wait. Accepted orders come first.
- A worker changes role only when the need is clearly different, so workers do not switch back and forth.
- Later, with skills, the assignment prefers the most skilled free worker for each role.

**Reasons:** the player sees the business react to its situation, and it needs no micromanagement.

### Levels of control

**Proposed (V1).**
- **Family policy:** a target for many businesses, for example a bread price for all bakeries of the family. Each business moves toward the target with its automatic rules.
- **Business override:** a manual setting for one business, for example a manual price, wage, or supplier, or a lock on a worker. The business follows it exactly.
- **Automation:** with no policy and no override, the business uses its automatic defaults.
- Policies and overrides use administration (see [families](../families/README.md)).

**Reasons:** a family that sets good policies and places its businesses well needs few overrides. Micromanagement helps a small family. A large family must manage through policies.

### Land tax amount

**Proposed.**
- The land tax depends on the building type and on the footprint area. Larger and more productive types pay more, and a larger footprint pays more.
- The land tax also covers maintenance. There is no separate maintenance cost.
- In a merged building (see [population](../population/README.md)), each additional house adds less land tax than the house before it, down to a minimum for each house.

**Reasons:** a cost that grows with the footprint makes the use of land a decision. The lower cost for each additional house rewards families that build their houses together. The minimum keeps a very long building from paying almost nothing, so no limit on building size is necessary.

**Correction:** an earlier version of this proposal said that the footprint area has no effect. That was a recording error.

**Alternatives:** separate land tax and maintenance; a hard limit on the number of houses in a merged building instead of a minimum cost.

### Construction goods and labor

**Proposed.**
- In V0, construction uses timber only, plus money for labor.
- Construction labor is money only. There are no builder businesses or construction workers in V0.

**Reasons:** timber links the sawmill to the growth of the city, so the timber chain has two kinds of buyers. One construction good keeps V0 simple.

**Alternatives:** stone, tiles, and other materials (later, with more production chains); builder businesses with workers (later, possibly with a builders' guild, see [guilds](../guilds/README.md)).

### Demolition

**Proposed.** Demolition costs 25% of the money part of the construction cost and takes one in-game day. No goods return. For a merged building, the owner demolishes the whole building or one house at an end of it (see [population](../population/README.md)).

**Reasons:** demolition must cost something, but not so much that a family keeps a building that loses money.

### Business market rules

**Proposed.**
- An owner can list a business for sale with an asking price.
- Any family can make an offer for any business, listed or not.
- The owner can accept, counter, or decline. Offers expire after 3 in-game days.
- The sale includes the building, its stock, and its settings. Business-specific trade preferences reset to the new owner's family defaults.
- A merged building is sold whole, or one house at an end of it is sold. The building then splits.
- Workers stay, because people choose their employer themselves (see [population](../population/README.md)).
- An AI family accepts an offer that is equal to or more than its valuation of the business. The valuation uses the construction cost and the recent profit (see [ai-families](../../tech/ai-families/README.md)).

### Visibility of rival businesses

**Proposed.**
- **Public:** owner, building type, status (producing or stopped), sales prices, wage, and open jobs.
- **Private:** profit, stock, margins, suppliers, and customers. Each family sees its own trade with a rival business.

**Reasons:** sales prices must be public because buyers see all prices (see [trade](../trade/README.md)). Wages and open jobs must be public because people choose employers. Private profit makes the valuation of a business a skill.

**Alternatives:** everything public (simpler); estimates of rival profit.

**Effect on the UI:** the business market mockup shows the profit of rival businesses. It must change if this proposal is accepted.

### Automation in V0

**Proposed.**
- Three automatic defaults for each business: procurement (see [trade](../trade/README.md)), sales pricing (see [trade](../trade/README.md)), and wage (see [population](../population/README.md)).
- The player can override each one for each business, and set family-wide defaults. In V0, overrides are free. From V1, they use administration (see [families](../families/README.md)).
- Worker roles are automatic by default. The player can lock individual workers into a role (see "Roles inside a business").
- Purchase budgets and inventory targets come later.

### Businesses that merge

**Proposed.**
- When two businesses of the same type and the same family touch, they merge automatically into one business in one building. For example, two bakeries of one family side by side become one larger bakery.
- Businesses of different types or of different families never merge. A party wall stays between them. A rival's bakery next to a family's bakery stays a separate building.
- A merged business has one owner, one group of workers, one stock, one set of trade preferences, and one set of finances.
- A merged business gets economies of scale. The scale rule is open (see below).
- A merged business looks like one building, with joined roofs and walls. The player can see the size of a business from above.
- This extends "Houses that merge" (see [population](../population/README.md)) to all business types.

**Reasons:** a family that builds an industry in one place gets an advantage. To expand a business, the family builds next to it. The size of each business is visible in the city, which supports the design pillar "The economy is visible".

**Effect on other proposals:** the proposal "Footprint and capacity" (see [city-and-placement](../city-and-placement/README.md)) says that the footprint does not change capacity. If this proposal is accepted, the capacity of a merged business grows with its size.

**Open:**
- The scale rule: shared fixed costs, more output for each worker, more production lines, less land tax for each added part (as for merged houses), or a combination.
- Limits on the advantage, so that one family does not take over an industry: smaller returns above a size, longer delivery trips from one site, the supply of workers nearby, land tax. See "How do we prevent one family from becoming too powerful?" in [Game Design](../README.md).
- Sale and demolition of one part of a merged business.
- Can the owner keep a business separate, as for houses?

**Alternatives:** separate buildings with a party wall and no economic effect; a merge as a player action with a cost; a visual merge only.

### Reorder level

**Proposed.** A business orders an input when its stock falls below 50% of its storage capacity. One order is one cart load, which the seller delivers (see [trade](../trade/README.md)).

## Not in V0

- **Warehouses.** Later: family warehouses store goods and distribute them automatically to the family's nearby businesses.
- **Abandoned buildings**, with stages of disrepair.

## Open questions

- What happens when an owner does not pay the land tax? Decide together with abandoned buildings. For V0, see the negative treasury proposal in [families](../families/README.md).
- Can a family upgrade a building, for example to increase capacity? For houses, see the height upgrade proposal in [population](../population/README.md). Other building types are open.
- Do land tax and maintenance stay one cost, or become two costs?
