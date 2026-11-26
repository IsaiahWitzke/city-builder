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
  - Grain → flour → bread: mills make flour, bakeries make bread, people eat bread.
  - Logs → timber → furniture: sawmills make timber, furniture workshops make furniture, people buy furniture.
- In V0, grain and logs are imported, so the first step of each chain is not in V0.
- Later chain example: wool → yarn → cloth → finished cloth (sheep farms, spinners, weavers, fullers, merchants).

### Specialization and vertical integration

- A family can specialize or control a full supply chain. For example, a family with a sawmill can sell timber to other families, favor some furniture makers through trade preferences, open its own furniture workshop, buy a competing workshop, or expand into logging.
- Specialization makes a family an important supplier for the city.
- Vertical integration reduces dependence on other families but needs more capital and management.
- Advantages of specialization: see the proposal in [families](../families/README.md).

### Simulation baseline for V0

- The rough economics of V0 (rules, prices, wages, rents, AI investment) follow prototype round 5, scenario `market-town-growth`. See "V0 baseline" in [economy-math](../../tech/simulation-core/economy-math.md).

### Raw materials

- **V0:** grain and logs are imported. The external merchant sells them, and its carts bring them from the spawn point (see [trade](../trade/README.md)). V0 has no farms and no woodcutters.
- **V1:** farms are on the map. The player draws a farm's fields as areas on the map.
- **Later:** woodcutters cut forests on the map. Forests can be used up and replanted.
- Reason: a farm is very different from other buildings, because its fields are much larger than a town building. V0 starts with town buildings only.

## Proposals

### V0 goods

**Proposed.** Six goods:
- **Grain:** imported. Input of the grain mill.
- **Flour:** grain mill output. Input of the bakery.
- **Bread:** bakery output. A need of people.
- **Logs:** imported. Input of the sawmill.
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
1. Farms on the map (V1).
2. Stone and a quarry, for construction.
3. Wool → yarn → cloth → clothing.
4. Iron ore → iron → tools. Farms and other businesses need tools, which creates cross-links between chains.

### Quality

**Proposed.** Goods have no quality levels in V0.

**Reasons:** quality multiplies the number of goods and prices. It can come later if it makes interesting decisions.

## Open questions

- Do seasons affect production, for example grain harvests with farms in V1?
- Which chains does V1 add besides farms?
