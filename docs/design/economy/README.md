# Economy

**Status:** Decided for the goals, V0 chains, and raw material sources. Goods list, needs of people, reference prices, chain order, and quality are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 3.2, 6, 13, and 14 (Economy).

## Purpose

Define the goods, the production chains, and where raw materials come from.

## Decisions

### Goals

- The economy is one of the central systems of the game. Players build profitable businesses through specialization, trade, and competition.
- The long-term economy can have dozens of goods, but players do not have to manage every good.
- A player can spend the first hours on one industry, for example timber, and expand gradually.
- Unlike Victoria 3, the player specializes deeply in a product or service instead of managing the whole economy.
- Target for the full game: 30 to 40 goods, and 25 to 30 in the first large version.
- **Add a new good only if it makes an economic decision that is fun.** The important part is the relations between goods, not their number.

### Production chains

- Businesses change goods through production chains. The chains create dependencies between businesses that different families own.
- **V0 chains:**
  - Grain → flour → bread: farms grow grain on wheat fields, grain mills make flour, bakeries make bread, people eat bread.
  - Logs → timber → furniture: lumber camps cut logs in forests, sawmills make timber, furniture workshops make furniture, people buy furniture.
- The 2 chains have the same 3 steps: a raw material building (farm, lumber camp), a processing building (grain mill, sawmill), and a final product building (bakery, furniture workshop).
- Later chain example: wool → yarn → cloth → finished cloth (sheep farms, spinners, weavers, fullers, merchants).

### Specialization and vertical integration

- A family can specialize or control a full supply chain. For example, a family with a sawmill can sell timber to other families, favor some furniture makers through trade preferences, open its own furniture workshop, buy a competing workshop, or open a lumber camp.
- Specialization makes a family an important supplier for the city.
- Vertical integration reduces dependence on other families but needs more capital and management.
- Advantages of specialization: see the proposal in [families](../families/README.md).

### Simulation baseline for V0

- The rough economics of V0 (rules, prices, wages, rents, AI investment) follow prototype round 5, scenario `market-town-growth`. See "V0 baseline" in [economy-math](../../tech/simulation-core/economy-math.md).

### Raw materials

- **V0:** farms and lumber camps are on the map. A farm grows grain on its wheat fields. A lumber camp cuts logs from the trees of a forest near it.
- **Reasons:** the 2 chains mirror each other, so a player who knows one chain understands the other. Each chain starts on the map, so a family can control a whole chain, from the raw material to the final product.
- **Change:** this replaces an earlier decision. In V0, grain and logs were imported from the external merchant, farms came in V1, and woodcutters came later. The earlier reason was that farm fields are much larger than a town building; how fields and forests are placed is now an open question (see below).

## Proposals

### V0 goods

**Proposed.** Six goods:
- **Grain:** farm output. Input of the grain mill.
- **Flour:** grain mill output. Input of the bakery.
- **Bread:** bakery output. A need of people.
- **Logs:** lumber camp output. Input of the sawmill.
- **Timber:** sawmill output. Input of the furniture workshop and of construction sites (see [businesses](../businesses/README.md)).
- **Furniture:** furniture workshop output. A want of people.

**Reasons:** timber has two kinds of buyers, so the sawmill benefits from the growth of the city.

### Needs and wants of people

**Proposed.**
- **Bread is a need.** Each person eats one bread each day. A person without bread for some days leaves the city (see [population](../population/README.md)).
- **Furniture is a want.** A person buys furniture when the person's savings are larger than the price. Furniture wears out after some months, so demand continues.
- In V0, a person without furniture has no penalty.

**Reasons:** people spend their surplus wages on furniture, so the logs chain has demand without a complex happiness system.

**Alternatives:** furniture increases home quality or satisfaction, which affects whether a person stays.

### Reference prices

**Proposed.** Each good has a reference price, which is a design constant. The external merchant uses it (see [trade](../trade/README.md)), and the businesses of the starting village use it for their first prices.

### Order of later chains

**Proposed.**
1. Stone and a quarry, for construction.
2. Wool → yarn → cloth → clothing.
3. Iron ore → iron → tools. Farms and other businesses need tools, which creates cross-links between chains.

### Quality

**Proposed.** Goods have no quality levels in V0.

**Reasons:** quality multiplies the number of goods and prices. It can come later if it makes interesting decisions.

## Open questions

- Do seasons affect production, for example grain harvests?
- Which chains does V1 add?
- How does a family place farm fields? For example as areas that the player draws, or as grid points next to the farm building (as in the town prototype).
- Where do forests come from? For example forests on the starting map, trees that a family plants, or both. Can a forest be used up, and does it grow back?
- Does the external merchant still sell grain and logs in V0, for example as a fallback so that the chains can start before the first farm and lumber camp produce?
