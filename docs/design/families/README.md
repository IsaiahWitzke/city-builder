# Families

**Status:** Decided for V0 structure and for the direction of administration (V1). Setup, AI takeover timing, relations, specialization, family members, sources of administration, costs of control, and negative treasury are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 3, 7.4, 9 (ambitions), 10, and 14 (Multiplayer, Time and Simulation).
**Technology:** [ai-families](../../tech/ai-families/README.md), [client-server](../../tech/client-server/README.md).
**UI:** [family-overview](../ui/family-overview/README.md).

## Purpose

Define the family, which is what the player controls, and how human and AI families share the city.

## Decisions

### The family

- The family is the playable entity, not an individual character.
- A family owns businesses, buildings, roads, and one shared treasury.
- In V0, family members and the family's own home are not simulated. Later: see the proposal "Family members".
- A family can own any combination of businesses. No rule limits a family to one industry.
- Specialization emerges from investments. A family can diversify, integrate vertically, or enter an industry that a rival dominates.

### Human and AI families

- A human player or the AI controls each family.
- Both follow the same rules and have the same actions. Trade with an AI family is the same as trade with a human family (as in Europa Universalis IV).
- Every business belongs to a family. Small families are normal; a family with one business is common.
- AI families produce basic goods, supply missing goods, buy goods, compete, keep the economy active without human decisions, and sell businesses.

### Multiplayer structure

- All families share one physical city. There are no fixed roles and no separate territories.
- All players see the same game state. One central server holds it (see [client-server](../../tech/client-server/README.md)).
- Each family can build any business, compete for any land, buy from and sell to other families, favor or disfavor other families through trade preferences, and buy rival businesses.
- Cooperation and competition exist together. This interdependence is central to multiplayer.
- **V0:** two or three human families and several small AI families.
- **Singleplayer:** one human family against many AI families, with no network connection.
- Human families start with money only. They have no home and no fixed starting position (see [initial-map](../initial-map/README.md)).

### Disconnection and leaving

- When a player disconnects and others continue, the family's businesses keep running on automation: procurement, sales prices, and wages use their automatic defaults. The family makes no strategic decisions (construction, purchase or sale of businesses) until the player returns.
- When a player stops participating, the AI takes over the family.
- Families cannot merge or form coalitions (not in V0 or V1).

### Goals

- There is no formal winner or loser. Families choose their own ambitions (see [Game Design](../README.md), section 4).

### Administration

**Decided direction. V1, not in V0.** In V0, manual control is free. "Administration" is a working name.
- Administration is the family's capacity for manual control.
- **Money is the only resource.** A family gets more administration only with money. There is no second currency.
- **Upkeep while active:** a manual control uses administration for as long as it is active. A change itself costs nothing, so a player can pause and adjust freely (see [time-and-pace](../time-and-pace/README.md)).
- **Levels:** family-wide policies cost little. Overrides for one business cost more: a manual price, wage, or supplier, or a lock on a worker (see [businesses](../businesses/README.md)).
- **No actions on individual people** other than a lock into a role (see [population](../population/README.md)).
- **Diseconomies of scale:** it is economically infeasible to micromanage every business of a large family. Micromanagement helps at the start. It is not the goal.
- Without administration, businesses run on automation. Automation is less efficient, but it never collapses (see [businesses](../businesses/README.md)).

## Proposals

### Family setup

**Proposed.**
- Each human player chooses a family name and a family color.
- Family colors come from a fixed palette that differs from the roof colors (see [art-style](../visual/art-style/README.md)).
- All human families start with the same amount of money: enough for about two businesses and one house, including construction goods. Playtests decide the number.

**Reasons:** an equal start is fair. A limited start forces a first strategic choice.

**Alternatives:** different start conditions for each family (more variety, less fair).

### Singleplayer setup

**Proposed.** The player selects 0–8 additional AI families. They join the AI families of the starting village.

### From automation to AI takeover

**Proposed.**
- A disconnected family runs on automation (decided above).
- If the player does not return within 1 in-game day, or when the host decides, the AI takes full control, including strategic decisions.
- When the player returns, the player gets control back.

**Reasons:** this joins the two decisions above. A short disconnection does not let the AI change the player's strategy. A long absence does not leave a passive family in the city.

**Alternatives:** automation only, forever; AI takeover immediately.

### Relations instead of reputation

**Proposed.**
- No global reputation value.
- Later (not in V0): a relation value for each pair of families, as country opinions in Europa Universalis IV. Trade, prices, preferences, and hostile actions change it.
- In V0, relations exist only through trade preferences ([trade](../trade/README.md)).

**Reasons:** the frozen document doubted reputation. A pair relation is easier to understand and connects to trade preferences and to [politics-and-rivalry](../politics-and-rivalry/README.md).

**Alternatives:** global reputation with categories (reliable, generous, aggressive pricing); no relations at all.

### Specialization advantages

**Proposed.**
- V0 has no explicit specialization bonus. Advantages come from location (short travel times between a family's businesses) and scale.
- Housing has one scale advantage: houses of the same family that snap together merge into one building with a lower land tax for each house (see [population](../population/README.md)). Families then build housing districts.
- Later: an experience bonus for each family in each industry.

**Reasons:** location already rewards clusters (see [roads-and-transport](../roads-and-transport/README.md)). A bonus can come later if playtests show that specialization is not attractive.

### Family members

**Proposed (not in V0).**
- A family has a few named members: a head (a patriarch or a matriarch), children, and members who join by marriage or adoption.
- Members are characters, not workers. They do not work in businesses.
- Members age and die. When the head dies, an heir becomes the head.
- Possible roles: a member holds a council seat, leads a guild, manages the family's businesses in another city (see [inter-city](../inter-city/README.md)), or marries into another family to make an alliance.
- The player does not train members or manage their skills.

**Reasons:** a dynasty needs a few people that the player cares about (the dynasty part of the vision). A small number of members gives that without the micromanagement of a workforce.

**Contrast:** people have no life cycle (see [population](../population/README.md)). Only family members have one.

**Alternatives:** no family members (V0); members as names only, with no effect.

### Sources of administration

**Proposed.**
- **Base:** the family head gives a small amount for free, so a new family can fully control its first few businesses. Later, each family member adds a little (see "Family members").
- **Counting house:** a business type that produces administration for its owner family. Its workers are clerks and bookkeepers. They come from the population and get a wage, as other workers do. The counting house pays land tax.
- **Smaller returns:** each additional clerk gives less administration than the clerk before, because more clerks need more coordination. Playtests decide the curve.

**Reasons:** administration becomes wages and land tax, so money stays the only resource. A counting house is visible in the city, and its clerks compete with other businesses for workers.

**Historical basis:** Italian merchant houses kept a counting room with bookkeepers. The account books and letters of Francesco Datini, a merchant of Prato (14th century), still exist.

**Alternatives:**
- Clerks with no building; a monthly payment for administration with no workers.
- A steward's office that halves the upkeep of the businesses in its area. Not chosen: one building type keeps administration simple.

### Costs of control

**Proposed.** The upkeep of each active control:
1. **Family policy (low):** for example "target bread price 2.0 at all my bakeries" or "pay 10% above the town average". The upkeep grows only a little with the number of businesses that the policy covers.
2. **Business override (higher):** a manual price, wage, or supplier, or a lock on a worker, in one business.

Playtests decide the numbers. If the upkeep becomes larger than the capacity (for example, a counting house closes), the newest controls stop first, and the businesses go back to automation.

### Negative treasury

**Proposed for V0.**
- The treasury can become negative.
- While it is negative, the family cannot start construction, buy businesses, or make offers.
- Monthly costs (land tax, road maintenance) continue.
- Later: debt and confiscation, together with abandoned buildings (see [businesses](../businesses/README.md)).

**Reasons:** V0 needs a rule, but the full design of unpaid land tax waits for abandoned buildings.

## Open questions

- How do we prevent one family from becoming too powerful? Candidate mechanisms that can emerge: land tax for each building, delivery fees and delivery workers when a family spreads out, AI families that prefer smaller suppliers, guild relations ([guilds](../guilds/README.md)), and political counterweights ([politics-and-rivalry](../politics-and-rivalry/README.md)). Decide after playtests.
- Do AI families have personalities or difficulty levels? See [ai-families](../../tech/ai-families/README.md).
- A family can place one house between a rival's houses to stop a merge. Is that good rivalry, or griefing that needs a rule?
- Family members: do they have traits? What happens when a family has no heir?
- Does the political influence in [politics-and-rivalry](../politics-and-rivalry/README.md) conflict with "money is the only resource"?
