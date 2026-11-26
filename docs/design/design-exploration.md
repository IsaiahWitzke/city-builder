# Medieval Dynasty City Builder
## Game Concept & Design Exploration

> **Frozen on 2026-11-22.** This document records the initial design exploration. It is not updated anymore and is not authoritative. Current decisions are in the [design](README.md) and [technical](../tech/README.md) document trees. If this document conflicts with them, they take precedence.

**Version:** 0.3 (final)  
**Status:** Frozen. Initial design exploration; V0 scope defined (see 13)

---

# Terminology

- **Family:** a playable entity. A family owns businesses, property, and a shared treasury. A human player or the AI controls it. The family's own home is not simulated.
- **Household:** a group of residents that lives in a home. Households rent homes, work for businesses, and buy goods.

---

# 1. The Vision

A multiplayer medieval city-building and economic simulation where players control competing merchant families, each building an economic empire within a shared, evolving city.

Players build on free land, construct buildings, establish businesses, manage production, set trade preferences, and compete for economic and political influence.

The city is a shared creation. Players can cooperate to develop it, compete for its most valuable land and resources, or use their economic power to undermine their rivals.

The game combines elements of:
- Traditional city builders: physically constructing and expanding a city.
- Economic simulations: managing businesses, production chains, supply, demand, and trade.
- Grand strategy games: competing for influence, forming alliances, and navigating political relationships.
- Dynasty simulations: developing a family's wealth, reputation, and influence over time.

The primary inspiration is the feeling of building a lasting economic dynasty in a living medieval city.

**The central fantasy: Build a family empire, and watch the city grow around it.**

# 2. Scope and Setting

## 2.1 One city, not an entire kingdom

The game focuses on one city.

Rather than simulating an entire kingdom like Europa Universalis, the game concentrates on the economic and political relationships within a single urban environment.

Other towns and cities exist outside the playable map. They are represented through abstract relationships, trade agreements, external merchants, and political connections.

This allows the game to have a larger world without having to simulate it.

For example:
- A family might establish a long-term lumber supply agreement with a merchant in a neighboring town.
- Players might cultivate relationships with powerful families elsewhere.
- External trading partners might refuse to do business with a local rival.
- A family might develop a reputation throughout the region.

These relationships provide strategic depth without requiring additional playable cities.

## 2.2 Historical inspiration

The setting is inspired by medieval and Renaissance European towns, particularly the economic and political dynamics of places such as Florence and Ghent.

Historical inspiration includes the following. These are inspiration only; most of them are not modeled in the game:
- Merchant families and dynasties.
- Craft guilds and occupational organizations.
- Feudal land ownership and urban development.
- Merchant banking and commercial networks.
- Town councils and local government.
  - Exception: the council may need to be simulated for public infrastructure. For example, a family could push the council to build a bridge in a part of town that favors it over its rivals.
- Political patronage and family rivalries.
- Competition over markets, resources, and trade privileges.

Historical accuracy is a source of inspiration, not a strong constraint.

The game should prioritize interesting mechanics over faithfully recreating every historical institution.

# 3. Player Identity: The Family

Each player controls a family or dynasty.

The family is the primary economic and political entity, rather than an individual character.

All of the family's businesses, buildings, property, and financial assets contribute to a shared treasury.

Individual family members do not need to be simulated in detail. The family name represents the collective interests and accumulated legacy of the organization.

## 3.1 Families are not restricted to industries

A family can own any combination of businesses.

For example, the House of Mills might own:
- Two grain mills.
- A sawmill.
- A warehouse.
- A wool-weaving workshop.
- Several residential properties.

Another family might own competing mills.

There is no rule that says one family owns an entire industry or must remain within its original specialization.

## 3.2 Specialization emerges organically

Families can develop advantages through their investments and activities.

For example:
- A family operating several quarries and sawmills becomes particularly efficient at supplying construction materials.
- A family operating farms and mills develops expertise in grain production and processing.
- A family operating warehouses and merchant businesses becomes particularly effective at logistics and trade.
- A family operating workshops develops expertise in manufacturing.

Specialization should provide advantages without restricting what families can do.

Players should be able to diversify, vertically integrate, or enter industries currently dominated by competitors.

## 3.3 Family reputation

(this point im not super sure about ... im debating just dropping it... i think that this can potentially be simulated better just with relationship opinions like countries opinions of each other in EU4 or something... )

A family's reputation could become an important long-term asset.

Examples:
- Known for reliable deliveries.
- Known for high-quality products.
- Known for aggressive pricing.
- Known for financial generosity.
- Known for political connections.

Reputation can influence trading relationships, political opportunities, and the willingness of other families to cooperate.

# 4. The City

## 4.1 A shared physical environment

All players operate within the same city.

They compete for:
- Valuable land.
- Access to rivers and roads.
- Proximity to markets.
- Access to suppliers and customers.
- Strategic locations for warehouses and workshops.
- Opportunities for urban expansion.

The city should not be divided into isolated player territories.

### Zones of control

- Zones of control are not drawn by players. They emerge from where each family's buildings are.
- Map modes highlight the buildings that each family controls.
- A family's businesses work best when they are close together, because transport cost depends on travel time (see 7.2).
- Future idea (not in V0): hostile actions between families. When hostility between two families becomes very bad, a family could raid a rival's building, for example with hired thugs. A raid is much easier to start from buildings that the attacker controls nearby. A building surrounded by an enemy's zone of control is therefore at risk, which gives its owner a reason to sell or abandon it.

Families can build on any free land: land with no building on it and no road that another family maintains (see 4.2).

This creates natural spatial competition.

For example:
- Two families want land next to a river for industrial purposes.
- One family builds a market near another family's residential development.
- A family builds or buys all the buildings surrounding an important marketplace.
- A competitor establishes a workshop directly beside an existing business.

The physical layout of the city becomes part of the economic game.

## 4.2 Organic layout: free placement, vector roads, and deforming footprints

The city has no grid and no fixed plots. Old European towns have no 90° corners, and the layout should emerge from where families place buildings and where traffic goes.

References: Manor Lords (plots that bend along roads), Townscaper (modules deformed to fit irregular shapes), Foundation (roads that form from villager movement), Cities: Skylines (player-drawn, editable roads), and Age of Empires III (buildings that snap to roads and neighbors).

### Roads are lines

- Roads, tracks, and desire paths are lines with nodes, so buildings can snap to them and intersections are well defined.
- Players can draw new roads anywhere, as in Cities: Skylines.
- Players can upgrade a desire path to a road.
- Players can edit roads: add a node in the middle of a line and move it. For example, a player can bend a road to make space for a building.

### Desire paths

- Carts and people can leave the road network and travel across open ground between buildings.
- A cart leaves and rejoins the network at the points that give the lowest total cost. These points can be in the middle of a road.
- Nearby trips merge into the same candidate line, so traffic accumulates on it.
- When enough traffic uses a candidate line, it becomes a track. The track joins the network at new nodes where needed.
- Unused tracks decay and disappear.

Inspiration: the active walker model of trail formation (Helbing, Keltsch & Molnár, "Modelling the evolution of human trail systems", Nature, 1997). Traffic makes ground more comfortable, unused ground returns to grass, and trails merge into a compromise between short routes and shared routes.

### Building placement

- Each building type has an ideal footprint.
- When the player places a building, its edges snap to nearby roads and to the walls of neighboring buildings.
- The footprint deforms into a polygon that fills the available space. Four sides is normal, but five or six sides are allowed when that fits better.
- Limits on corner angles and area keep the shapes believable. If the space does not fit the limits, the placement is invalid.
- The player decides the space between buildings. Snapping to a neighbor shares a wall, as in a medieval row of houses. A small gap leaves an alley where a path can form later.

### Building generation

The game generates each building on its deformed footprint. Two possible techniques:
- **Cage deformation** (Townscaper): artists model building pieces on a square, and the game stretches them to fit a four-sided shape. Five- and six-sided shapes can be split into four-sided pieces from their center.
- **Procedural walls and roof:** the game extrudes the walls from the footprint and generates the roof with a straight-skeleton algorithm, which can make a hip roof for any polygon.

### Building states

Each building is in one of these states:
- **Under construction:** with several stages of completeness.
- **Completed and operating.**
- **Abandoned:** with several stages of disrepair. Abandoned buildings are not in V0 (see 8.2).

Each building type has a visual model (prefab) for each state and stage. Roads under construction also go through construction stages.

### Building and road rules

- The family that builds or upgrades a road owns and maintains it (see 7.2).
- A family can build over a desire path or a track.
- A family cannot build over a road that another family maintains.
- A family cannot edit a road that another family maintains.
- When a family moves a road, buildings that snapped to it stay where they are. Carts still need to reach those buildings, so new desire paths form between them and the moved road.

### Initial map

- Terrain: about half forest and half open fields. In V0, forests and fields are scenery only (see 6.1).
- One dirt road (a track) meanders through the map and leads to the edge of the map. At its end is a spawn point where the external merchant's carts enter and leave (see 7.5).
- A small village already exists along the road. AI families own its houses and businesses, households live there, and its production chains already work. The economy works from the first minute, and players can buy existing businesses immediately.
- The village includes the lord's house and the town council house. In V0 they are landmarks only, because politics is not in V0.
- Human families start with money only. There is no family home and no fixed starting position. Each family chooses where to build.
- The V0 map is hard-coded: one hand-made map. Generated maps may come later.

### Open questions

- **Road spam:** a family could build roads over prime locations to block its rivals. V0 approach: road maintenance costs money every month (see 7.2), so road spam is expensive. If playtests show that this is not enough, revisit. One earlier idea: a family can pay a large price to move or delete a rival's road. But then a rich family could delete all of its rivals' roads.

# 5. Businesses and Ownership

Families own individual businesses and buildings, not entire industries.

Each business operates as an independently simulated economic entity.

A business might have:

| Attribute | Description |
|---|---|
| Owner | The family that owns it |
| Building type | Mill, bakery, farm, workshop, etc. |
| Workers | Employees working there |
| Inputs | Resources required for production |
| Outputs | Goods produced |
| Inventory | Stored goods |
| Production capacity | Maximum production |
| Suppliers | Businesses supplying inputs |
| Customers | Businesses or households purchasing outputs |
| Finances | Revenue and expenses |

Businesses should operate continuously.

Workers arrive, production takes place, goods accumulate, and deliveries are dispatched.

The player should be able to inspect individual buildings and understand their economic performance.

## 5.1 Business acquisition

There are two primary ways to expand.

**Construct new businesses:**
- Place a building on free land (see 4.2).
- Pay the construction cost (see 8.2).
- Hire workers.
- Acquire inputs.
- Begin production.

**Acquire existing businesses:**
- Purchase a business from another family, human or AI-controlled.
- Acquire struggling or unprofitable operations.
- Enter an industry without constructing a new facility.

This creates a property and business acquisition market.

## 5.2 Automation

Granular business management should be available, but repetitive management should be automatable.

Potential automation options:
- Manual configuration of suppliers and customers.
- Automatic purchasing within specified budgets.
- Automatic inventory management.
- Automatic sales and customer discovery.
- Automated business operation based on player-defined priorities.

Automation should reduce micromanagement without hiding the underlying simulation.

Supplier and customer selection uses the trade preference system (see 7.3).

# 6. The Economy

The economy is one of the central systems of the game.

The goal is to create a world where players can build profitable businesses through specialization, trade, and competition.

## 6.1 Goods and resources

The economy could contain dozens of goods and resources.

However, players should not be required to manage every resource.

A player might spend the first several hours almost exclusively focused on lumber production.

They can gradually expand into related industries as their family becomes wealthier.

This is an important distinction from large-scale economic simulations such as Victoria 3: the player should be able to specialize deeply in a particular product or service rather than having to manage the entire economy.

### Where raw materials come from

- **V0:** grain and logs are imported. The external merchant sells them, and its carts bring them in from the spawn point (see 7.5). V0 has no farms and no woodcutters.
- **V1:** farms are on the map. The player draws a farm's fields as areas on the map.
- **Later (version not decided):** woodcutters cut forests on the map. Forests can be used up and replanted.
- The map is large. Forests and fields cover most of it, but players usually zoom in on the town.

Reason: a farm is very different from the other buildings. Its fields are much larger than a town building. V0 starts with the town buildings only.

## 6.2 Production chains

Goods are transformed through production chains.

Potential examples:

In V0, grain and logs are imported, so the first step of these chains is not in V0 (see 6.1).

**Grain → Flour → Bread**
- Farms produce grain.
- Mills process grain into flour.
- Bakeries turn flour into bread.
- Households consume bread.

**Logs → Timber → Furniture**
- Woodcutters produce logs.
- Sawmills process logs into timber.
- Furniture workshops turn timber into furniture.
- Households purchase furniture.

**Wool → Yarn → Cloth**
- Sheep farms produce wool.
- Spinners produce yarn.
- Weavers produce cloth.
- Fullers finish the cloth.
- Merchants sell the finished product.

These chains create dependencies between independently owned businesses.

A family that specializes in lumber might sell timber to several competing furniture makers.

## 6.3 Specialization versus vertical integration

A particularly interesting strategic decision is whether to specialize or control an entire supply chain.

For example:

A family operating a sawmill can:
- Sell timber to other families.
- Favor particular furniture makers through its trade preferences (see 7.3).
- Open its own furniture workshop.
- Acquire a competing furniture business.
- Expand into logging to secure its own raw materials.

Each option has advantages and tradeoffs.

Specialization creates opportunities to become an important supplier to the rest of the city.

Vertical integration reduces dependence on other businesses but requires more capital and management.

# 7. Trade and Logistics

## 7.1 Physical trade

Trade should be represented physically in the city.

If a family purchases lumber from another family, carts should actually transport the lumber to the buyer's business.

The process might look like:

1. A buyer identifies a need for lumber.
2. The buyer selects a supplier, automatically or manually, using its trade preferences (see 7.3).
3. The supplier allocates lumber from its inventory.
4. Carts are dispatched.
5. Carts travel through the city's roads.
6. Lumber arrives at the buyer's business.
7. The buyer's business consumes the lumber.

This makes trade visible and gives the city a sense of economic activity.

The player should be able to see the consequences of their business decisions.

## 7.2 Roads and transportation infrastructure

**Status: Core direction established; implementation details remain open.**

Roads are player-built infrastructure, but the transportation network is not limited to the roads the player constructs. Carts use pathfinding to select routes based on efficiency. When an unpaved or informal route across the terrain is cheaper or faster than following a constructed road, carts may take that route instead.

Repeated traffic can therefore create informal tracks. The player can invest in improving and maintaining those tracks, turning useful routes into better infrastructure.

This creates a feedback loop:
- The player builds roads to make important journeys more efficient.
- Carts evaluate roads and other traversable routes when choosing where to travel.
- Traffic reveals desire lines where the constructed network does not serve movement efficiently.
- The player can upgrade and maintain useful informal tracks.

Roads are intended to matter economically because travel time and route efficiency affect the movement of inputs and outputs between businesses. Roads, tracks, and desire paths are lines (see 4.2).

Transport cost model:
- The buying business pays a constant cost for each unit of cart travel time.
- Carts choose the route with the lowest travel time.
- Open ground is slowest. Desire paths and tracks are faster. Roads built by players are fastest.

Road costs and ownership:
- Building or upgrading a road works like a construction site (see 8.2): it buys goods through the trade preference system, carts deliver them, and the family also pays money for labor.
- The family that builds or upgrades a road owns it.
- The owner pays a monthly maintenance cost based on the road's length. This works like the land tax for buildings (see 8.2).
- If the owner stops paying, the road decays back to a track, and other families can build over it again (see 4.2).

Historical inspiration: roads could emerge through repeated use before being improved or maintained by local communities, landholders, or town authorities. For gameplay, the player should have direct agency over road construction rather than needing to simulate the historical allocation of road-maintenance obligations.

## 7.3 Trade preferences

**Decision: There is no single, centralized market price for a good.** Prices and trade relationships are determined independently by individual businesses.

Each business evaluates potential trading partners when deciding where to purchase its inputs or where to sell its output. Households use the same evaluation when they buy goods (see 8.3). These decisions can take into account:

- The price offered by the supplier or buyer.
- Transportation costs, based on the travel time of the fastest route (see 7.2).
- Family-level trade preferences, such as favoring or disfavoring businesses owned by particular families.
- Business-specific preferences and restrictions.
- Other characteristics of potential trading partners, such as availability and reliability.

**Automatic procurement:** By default, businesses manage their own suppliers automatically. At regular intervals (initially proposed as every five in-game days), they reconsider available suppliers and may switch if they find a more attractive option.

**Manual procurement:** Players can instead manually assign a supplier for each input. In this mode, the business remains committed to that supplier until the player changes the assignment, even if the supplier becomes unavailable.

**Sales pricing:** By default, a business sets its price automatically:
- **Cost-plus:** price = production cost (inputs, wages, and land tax) + a margin that the player sets.
- **Automatic margin adjustment:** the margin decreases when unsold stock accumulates, and increases when the business sells out.

Players can instead set sales prices manually, either as fixed prices or as minimum acceptable prices. Sales pricing is independent of how the business sources its inputs.

References: the cost-plus margin follows the original idea of a markup over input cost. The stock-based adjustment is similar to Patrician and Port Royale, where each town's price depends on its stock. Victoria 3 uses one central price for each market, which this design rejects.

Players can configure trade preferences at multiple levels:
- **Family-wide policies:** Favor or disfavor businesses owned by particular families across all businesses they own.
- **Business-specific policies:** Override those preferences for individual factories and suppliers.
- **Explicit restrictions:** Prohibit particular businesses from trading with one another, or restrict access to selected trading partners.

Trade occurs directly between businesses. There is no centralized clearinghouse that determines prices or allocates goods. Businesses establish their own supplier and customer relationships, and goods are physically transported between them using carts.

This system is intended to make supply chains emerge organically from the individual decisions of businesses and the commercial preferences of the families that own them.

**Future idea (not in V0):** trade agreements between families that influence the preference system and other systems.

**Offer discovery (V0):** full information. Each buyer sees the current price of every seller in the city. A later version could limit information, for example to nearby or previously used sellers.

**Open questions:**
- Can a seller charge different prices to different families? For example, a small markup for an ally and a large markup for a rival.

## 7.4 AI-controlled families

Every business is owned by a family.

A family is controlled by a human player or by the AI. Both follow the same rules and have the same actions. From a player's point of view, trade with an AI family is the same as trade with a human family. Europa Universalis IV uses the same model.

Families can be small. A family that owns only one business is normal.

AI families are important, because the city should not depend entirely on human decisions to function.

AI families:
- Produce basic goods.
- Supply missing resources.
- Purchase goods.
- Provide competition.
- Keep the economy active independently of human decisions.
- Sell businesses to other families.

## 7.5 External trade

In V0, raw materials (grain and logs) are imported through the external merchant. From V1, farms on the map produce grain (see 6.1).

### V0: the external merchant

- V0 has one simple external merchant: a business owned by an external AI family.
- It buys any surplus goods at a low price and sells goods at a high price.
- Its prices are always worse than the prices of a working local economy, because goods must travel to and from other towns.
- It acts as a price floor and a price ceiling, so a production chain cannot stop completely when a local buyer or supplier is missing.
- In V0, it is the only seller of grain and logs (see 6.1).
- Families trade with it through the normal trade preference system (see 7.3).
- There is no city gate in V0. "External merchant" is only a term.
- The external merchant's carts enter and leave at a spawn point at the end of a dirt road on the map edge (see 4.2). They use the same pathfinding as other carts, so players can upgrade that road.

### Later: full external trade

Neighboring towns provide additional economic opportunities.

These relationships are abstracted rather than physically simulated.

Players can:
- Import goods.
- Export surplus production.
- Establish long-term trading relationships.
- Develop exclusive arrangements.
- Build relationships with external merchant families.

# 8. Land and Urban Development

Location and city development should be important gameplay systems.

## 8.1 Greenfield development

Land that nobody owns is free. A family pays only the cost of the building that it places there.

The game does not model land purchases or development rights from the lord.

Historical inspiration (not modeled): a lord could develop farmland into a new market town by laying out streets and plots, offering plots to merchants and craftspeople, and collecting rents and market fees. An example is Baldock in England in the 12th century.

Future idea (V2 or later): the lord is an autonomous entity with its own decisions, and families can influence it.

## 8.2 Property rights

The game does not simulate plots or land purchases.

- **Construction cost:** a one-time cost when the family builds the building. It has two parts:
  - **Goods:** the construction site works like a temporary business. Its inputs are goods (for example timber), which it buys through the trade preference system (see 7.3). Carts deliver them, and the building is complete when all inputs arrive.
  - **Money:** the family also pays money for labor.
- **Land tax:** the owner pays a monthly land tax to the lord for each building.
- **Ownership:** families own buildings, not land. Once a building is placed, its footprint is fixed, and families buy and sell the building (and the business in it).
- There are no development rights or restrictions on permitted use.

The land tax gives families a reason to keep their buildings profitable. An unprofitable building still costs land tax each month, so the owner must make it profitable, sell it, or demolish it. Demolition also costs money.

Historical basis: in some English towns, burgage tenure let occupants hold urban plots in exchange for a regular rent.

Future idea: families with influence over the lord or the town council could restrict what their rivals can build.

Open question (decide when we design abandoned buildings): what happens when an owner does not pay the land tax? For example, the lord confiscates the building, or the debt grows.

## 8.3 Organic urban expansion

The city should grow in response to economic activity.

As businesses expand:
- Workers need housing.
- Households need food and services.
- Businesses need warehouses and workshops.
- Roads become more important.
- New markets become viable.
- Previously rural land becomes attractive for development.

This creates a feedback loop between economic growth and urban growth.

### Housing is a business

- Any family can build and own residential property. Households rent homes from it.
- A household chooses a home by rent, quality, and distance to work.
- Housing grows organically with no special system: families, including AI families (see 7.4), build housing when rents are high.
- A family can specialize in housing. Its investments help some industries more than others, because housing location affects where workers are available.

### Households choose their own jobs

- Landlords only collect rent. They do not control where their tenants work.
- A household chooses its employer by wage and commute distance. Skilled households also consider the employer's guild relationship (see 11.1).
- Housing near a business helps that business get workers, but rivals can still hire those tenants.

Rejected alternative: housing businesses produce labor as a good and sell it to other businesses. A family that owned most of the housing could then stop its rivals from getting any workers. Historically, landlords also did not control where tenants worked.

### Wages

- Each business sets its own wage.
- By default, the wage adjusts automatically: it increases when the business cannot fill its jobs, and decreases when many people apply. This matches the automatic sales pricing (see 7.3).
- Players can set a wage manually.

### Households buy goods directly

- Households earn wages from their employers. They pay rent to their landlord and buy goods with the rest.
- A household buys goods such as bread and furniture directly from the businesses that make them.
- A household chooses where to buy with the same evaluation that businesses use: price, travel time, and preferences (see 7.3).
- The landlord does not buy goods for its tenants.

V1: shops and market stalls become a business type. A retail business buys from producers and sells to nearby households.

### Households arrive and leave

- New households arrive when the city has empty homes and open jobs.
- A household leaves after some time without a job, a home, or enough food.
- Households arrive and leave on the same road as the external merchant (see 4.2), so players can see newcomers walk in.
- Population classes are not in V0.

### People are simulated

- Households collect goods themselves. A business does not deliver to households.
- People are simulated agents. People do for households what carts do for businesses: a person carries bread from the bakery to the home, as a cart carries timber from the sawmill to the furniture workshop.
- Each person follows a daily schedule. Example: home → bakery → work in the morning, and work → home (possibly via the bakery) in the evening.
- People use the same pathfinding as carts, and their traffic also forms desire paths (see 4.2).
- Walking time counts in a household's choice of home, job, and seller (see 7.3).
- Players can watch the daily flows: people going to work and to the bakery in the morning, carts moving between businesses during the day, and people going home in the evening.

# 9. Politics and Competition

The game should allow families to compete through economic, political, and social influence.

There is no formal winner or loser.

Instead, families pursue different forms of success.

Potential ambitions include:
- Becoming the wealthiest family.
- Dominating a particular industry.
- Owning a substantial portion of the city.
- Controlling important supply chains.
- Becoming politically influential.
- Establishing powerful external relationships.
- Building the most prestigious properties.

## 9.1 Historical inspiration: The Medici

The Medici family of Florence provides an excellent historical reference.

The Medici accumulated enormous wealth through banking and commerce, developed relationships with influential people, and eventually became the dominant political family in Florence.

Their rivalry with the Albizzi family illustrates how economic and political competition could become intertwined.

In 1433, Cosimo de' Medici was arrested and exiled. In 1434, he returned after the political balance shifted, and the Albizzi and their allies were exiled.

This suggests several potential mechanics:

- Economic wealth creates opportunities for political influence.
- Political connections can protect economic interests.
- Families can cultivate relationships with council members.
- Political opponents can attempt to exile or undermine rivals.
- Control of government can be contested without necessarily conquering the city.

## 9.2 Political institutions

Three major institutions could exist.

**The Lord**
- Collects land taxes (see 8.2).
- Can influence major city development.
- Land ownership and development permissions are not modeled (see 8.1 and 8.2).

**The Town Council**
- Regulates everyday city affairs.
- Influences markets and infrastructure.
- Can grant or restrict certain privileges.
- Can be influenced by wealthy families.

**Guilds**
- Represent specific trades.
- Regulate professional standards and entry.
- Influence commercial privileges.
- Can become important political organizations.

The exact balance between these institutions remains open.

## 9.3 Political competition

Families might:
- Lobby for favorable regulations.
- Secure exclusive market privileges.
- Influence council members.
- Finance public infrastructure.
- Sponsor religious or civic institutions.
- Form political alliances.
- Pressure external trading partners to avoid local rivals.
- Undermine competitors' reputations.

For example, a family that dominates the local grain supply might use its political influence to restrict new mill construction.

A rival could retaliate by securing a favorable trade agreement with an external supplier.

Political influence should be relational rather than a simple technology tree.

## 9.4 Rivalries and violence

Historical family competition could become violent.

The Pazzi conspiracy of 1478, in which members of the Pazzi family and their allies attempted to assassinate Lorenzo and Giuliano de' Medici, is a particularly dramatic example.

Violence could exist as a potential escalation mechanic.

However, economic and political competition should be the primary focus.

# 10. Multiplayer Structure

Players compete within the same physical city.

They are not assigned permanent economic roles or separate territories.

Each family can:
- Build any type of business.
- Compete for the same land.
- Purchase from other families.
- Sell to other families.
- Favor or disfavor other families through trade preferences (see 7.3).
- Acquire competing businesses.
- Form alliances.
- Compete for political influence.

The game should support both cooperation and competition.

A family might depend on another family's lumber supply while simultaneously competing with it in the furniture market.

This interdependence is central to the multiplayer experience.

External relationships with neighboring towns can create another layer of diplomacy and economic leverage.

# 11. Historical Guilds and Construction

Guilds were associations of people working in particular trades.

They regulated aspects of professional practice, training, quality, and access to certain occupations.

They were also sometimes politically powerful.

An interesting historical example is Ghent in 14th-century Flanders.

Weavers and fullers worked in different stages of the cloth industry and had conflicting economic and political interests.

The fullers processed and finished woven cloth. Their disputes with the weavers included strikes and violent clashes.

This illustrates how businesses and occupations could be economically interdependent while still having competing interests.

Construction trades are another possible inspiration.

Medieval construction involved specialized crafts:
- Stonemasons.
- Carpenters.
- Blacksmiths.
- Glaziers.
- Tilers.
- Roofers.

These trades could participate in large construction projects.

For the game, however, players should not be forced to control particular guilds.

They control families that own individual businesses across different industries.

Guilds can instead exist as institutions that influence the rules of commerce and professional activity.

## 11.1 Guilds and skilled labor

**Status:** Not in V0. Add after the prototype proves the core economy.

Guilds control access to skilled workers. A family with good guild relations can hire skilled workers easily. A family with bad relations has difficulty.

Historical basis: journeymen's brotherhoods in German and French towns could boycott a master or an entire town. Their members then refused to work there.

### Structure

- Each household has a skill: unskilled, or a specific trade (weaver, miller, carpenter).
- Initially, each skilled trade has one guild.
- Each family has a relationship value with each guild.
- Households choose their employer. A skilled household compares wage, commute distance, and the employer's guild relationship.

### Relationship changes

The relationship increases when a family:
- Pays the guild wage or more.
- Keeps its workers employed.
- Donates to the guild (guild hall, feasts, chapels).

The relationship decreases when a family:
- Pays wages below the guild rate.
- Lays off workers.
- Hires non-guild workers for guild jobs.

### Soft gate

The relationship is a soft gate, not a hard gate. A bad relationship makes skilled workers more expensive and slower to hire. It never makes them impossible to hire.

A hard gate could lock a family out of an industry permanently.

### Entry paths for new families

Without entry paths, the first family in an industry keeps it permanently: it has good relations, so it gets the workers, and rivals cannot get workers to build relations.

A new family can enter an industry by:
- **Paying more.** Higher wages compensate for a bad relationship.
- **Donating.** Fund the guild hall, a feast, or a chapel.
- **Using non-guild workers.** Unskilled or foreign workers are less productive, and the guild relationship gets worse. This creates the historical strikebreaker conflict.
- **Training its own workers.** Apprentices slowly become skilled workers.

### Future ideas

**Family membership and leadership (not in V1).** Families could join or lead guilds. In Florence, guild membership was required to hold public office, and the Medici belonged to the bankers' guild. This could connect guilds to the political system.

**Rival guilds.** Masters who are unhappy with their guild could split off and form a rival brotherhood. Families with bad relations with the old guild could then hire from the new one. This lets a rival family break an incumbent's hold on skilled labor.

### Open questions

- How does a family join or lead a guild?
- What causes masters to split off into a rival guild?
- How do rival guilds in the same trade compete for members?

# 12. Core Gameplay Loop

The emerging gameplay loop is:

1. **Choose a location:** Find free land, or buy an existing building or business.
2. **Construct or expand:** Build workshops, warehouses, farms, and other businesses.
3. **Establish supply:** Set trade preferences, or assign suppliers manually (see 7.3).
4. **Operate:** Hire workers, acquire inputs, and produce goods.
5. **Transport:** Move resources and finished products through the city using carts.
6. **Sell:** Set sales prices and deliver to the buyers that choose your business.
7. **Profit:** Accumulate wealth through successful business operations.
8. **Reinvest:** Expand existing businesses or diversify into new industries.
9. **Compete:** Respond to other families' investments, pricing, and trade relationships.
10. **Influence:** Gradually build economic, social, and political power.

The city evolves as a consequence of these decisions.

# 13. Initial Prototype Direction (V0)

The initial prototype should focus on proving the economic simulation and physical logistics.

The prototype should test whether it is enjoyable to watch resources move through the city, see businesses operate, and expand a family's economic footprint.

## 13.1 In V0

- One hard-coded map with a small starting village, AI families, households, and working production chains (see 4.2).
- Two or three human-controlled families.
- Several small AI-controlled families, some with only one business (see 7.4).
- Two production chains: **Grain → Flour → Bread** and **Logs → Timber → Furniture**. V0 businesses: grain mill, bakery, sawmill, and furniture workshop.
- Grain and logs are imported through the external merchant (see 6.1).
- One external merchant that buys surplus cheaply and sells goods expensively (see 7.5).
- Individual business ownership, and buying and selling of businesses between families.
- Basic inventories and workers.
- Housing as a business, and households that choose their own homes and jobs (see 8.3).
- Households that arrive when there are empty homes and open jobs, and leave when they lack a job, a home, or food (see 8.3).
- Households that earn wages and buy goods directly from businesses (see 8.3).
- Wages set by each business, with automatic adjustment or a manual wage (see 8.3).
- Simulated people who walk to work, collect goods, and go home on a daily schedule (see 8.3).
- The trade preference system: automatic and manual procurement, sales prices, and family-level and business-level preferences (see 7.3).
- Physical carts and deliveries. Transport cost is a constant cost for each unit of travel time (see 7.2).
- Vector roads: player-built roads, desire paths and tracks, upgrades, and road editing (see 4.2).
- Road construction cost, road ownership, and monthly road maintenance (see 7.2).
- Free building placement with deforming footprints (see 4.2).
- Building states: under construction (with stages of completeness) and operating (see 4.2).
- Construction sites that buy goods (for example timber) and pay for labor, and a monthly land tax (see 8.2).
- Real-time simulation on a central server (see 14).
- About 5 real minutes per in-game day, with a compressed calendar (see 14).
- A disconnected player's businesses keep running on automation (see 14).

## 13.2 Not in V0

- Guilds and skilled labor (see 11.1).
- Trade agreements between families (see 7.3).
- Political systems: the lord as an autonomous entity, the town council, and political influence (see 8.1 and 9).
- Family reputation (see 3.3).
- Families merging or forming coalitions (see 14).
- Procedural city generation (see 4.2).
- Abandoned buildings (see 8.2).
- Hostile actions between families, such as raids (see 4.1).
- Shops and market stalls as a business type (planned for V1, see 8.3).
- Farms with drawn fields (planned for V1, see 6.1).
- Woodcutters and forest use (see 6.1).
- Full external trade: relationships and arrangements with neighboring towns (see 7.5).
- Warehouses. In V0, each business stores its own inputs and outputs, and goods go directly from seller to buyer. Later: family warehouses that store goods and distribute them automatically to the family's nearby businesses.
- Congestion. In V0, carts and people never slow each other down. Later option: soft congestion, where a busy road becomes slower over several in-game days and wider or paved roads carry more traffic. Carts never block each other completely.

## 13.3 Not yet decided for V0

None. Technical decisions, such as server location, are in the [technical architecture](../tech/README.md).

# 14. Major Open Questions

The following decisions still need to be explored:

### Time and Simulation
- **Decision: Real-time simulation, in the style of Anno.** The city and its businesses operate continuously rather than advancing in discrete player turns.
- How quickly does the city evolve?
    - a: one in-game day lasts about 5 real minutes. This is long enough to watch the daily flows of people (see 8.3).
    - The calendar is compressed: a month is a small number of in-game days, so monthly costs such as the land tax come often enough.
    - Activities are also compressed: people get more done each day than in reality. For example, a building takes days to construct, not a year.
    - Exact numbers are decided in playtests.
- Does the simulation continue when players are offline?
    - a: no. The simulation runs only while the server runs, and the server runs only while a player hosts it or clients are connected to it.
- How are production and deliveries synchronized in multiplayer?
    - a: the obvious way a real time sim would work... everyone has the same view of the same game state (i.e. central server architecture)
- Does the server run on a host player's computer or in the cloud?
    - a: this is a technical decision. See the [technical architecture](../tech/README.md), section 4.
- When one player disconnects while others continue, do that family's businesses keep running?
    - a: yes, on automation. Procurement, sales prices, and wages use their automatic defaults (see 7.3 and 8.3). The family makes no new strategic decisions, such as building or selling businesses, until the player returns.

### Economy
- How are market prices determined?
  - a: there is no central market price. Each business chooses its trading partners (see 7.3).
- Can players set arbitrary prices?
  - a: yes, as fixed prices or minimum acceptable prices (see 7.3).

- How many goods should exist?

For the full game, I'd shoot for 30 to 40 distinct goods, maybe 25 to 30 in the first substantial version. The key is creating interesting relationships, not just stacking up commodities. You want a few clear chains, like grain to flour to bread, wood to furniture, wool to cloth to clothing, iron to tools with cross-links like tools needed by farms and mines. That gives enough use for the player to specialize without managing everything

only add a new good if it makes a genuinely fun economic decision.

### Logistics
- **Decision: Carts and roads matter.** Goods are physically transported between businesses, and carts travel through the city rather than having deliveries represented only as abstract transactions.
   - The buying business pays a constant cost for each unit of cart travel time. This gives players a reason to build supply chains near each other and to maintain infrastructure (see 7.2).
- **Decision: Players build roads.** Road construction is an explicit city-building activity and an investment decision for the player.
- **Decision: Carts use pathfinding.** Each cart chooses routes based on the relative travel cost of available paths. If a constructed road is not more efficient than travelling directly across the terrain, carts may create or follow an informal track instead.
- **Decision: Informal tracks can be improved.** Tracks created or used by traffic can subsequently be upgraded and maintained by the player.
- **Decision: Road representation.** Roads, tracks, and desire paths are lines with nodes. Players can draw, upgrade, and edit roads. See 4.2.
- Can roads become congested, and how should congestion affect route choice?
  - a: not in V0. A later option is soft congestion (see 13.2).
- Do warehouses automatically distribute goods?
  - a: warehouses are not in V0. Later, family warehouses distribute goods automatically to the family's nearby businesses (see 13.2).
- How important is distance to business profitability?

### City Building
- How are plots acquired?
  - a: they are not. There are no plots. Families pay a construction cost and a monthly land tax for each building (see 8.2).
- Can players build freely?
  - a: yes, on any free land, with deforming footprints (see 4.2).
- How is major public infrastructure (such as bridges) financed and constructed?
- How is the initial city generated?
  - a: in V0, the map is hard-coded. It contains forest, fields, a meandering dirt road with a spawn point for the external merchant, and a small working village (see 4.2).
- How do we prevent families from blocking rivals with road spam? (see 4.2)
  - a: in V0, monthly road maintenance makes road spam expensive (see 7.2). Revisit if playtests show that this is not enough.

### Politics
- How are the lord and town council represented?
- Can families directly influence regulations?
- How are guild privileges implemented?
- Can political influence be lost?
- How far should conflict escalate?

### Multiplayer
- Can players establish exclusive trade agreements?
  - a: this has already been established above... a player can manually tell their factories "give a 50% preference to X player's wool farms or w/e" (see 7.3). Formal trade agreements are a future idea, not in V0.
- Can families merge or form coalitions?
  - a: no... not right now for v0 or v1
- Can players acquire businesses from one another?
  - a: yes... this should be a core mechanic of the game too... a business might be unprofitable to you because its in a bad part of town, but might be profitable for another player because it's closer to their factories... they should be able to bought/sold between families
- How do we prevent one family from becoming overwhelmingly powerful?
  - a: idk yet... i think we figure this out later when this is a real issue... my idea is that dis-economies of scale should become emergent, and if you're specialized at something, you should be able to eek out some sort of advantage over the mega family somehow (relationships with AI families / better efficiency somehow / guild relations / ...)
- What happens when a player stops participating?
  - a: they get taken over by an ai

---

# 15. Guiding Design Philosophy

The game should not attempt to simulate everything.

It should simulate the things that create interesting decisions and visible consequences.

The economic system can be detailed without requiring players to manage every individual worker.

The city can be procedurally generated without being entirely random.

The political system can be historically inspired without reproducing every institution.

And the multiplayer experience should emerge from families having different economic interests while operating in the same physical environment.

**The ultimate goal is to create a city that feels alive because of the economic and political decisions made by the players.**

A player should be able to look at the city and say:

- That warehouse exists because my family built it.
- Those carts are carrying goods from my sawmill.
- That neighborhood grew because I invested in housing.
- That market is profitable because I chose the right suppliers.
- That rival family is now competing with me for control of the lumber trade.
- That new road was built because we convinced the council it was necessary.

The city is not just a backdrop for the game. It is the accumulated result of everything the players have done.

# 16. Decisions Recorded During Design Exploration

This section records decisions made while reviewing the major open questions. It distinguishes settled direction from implementation details that remain open.

## 16.1 Time and simulation

- The game is real-time, in the style of Anno.
- The city, businesses, workers, and transportation operate continuously.
- The simulation does not run while no player hosts the server or is connected to it.
- All players see the same game state from a central server.
- When a player disconnects while others continue, that family's businesses keep running on automation. The family makes no new strategic decisions until the player returns.
- One in-game day lasts about 5 real minutes. The calendar and activities are compressed, so a month is a few in-game days and a building takes days, not a year.
- Tick rate and server location are technical decisions (see the [technical architecture](../tech/README.md)).

## 16.2 Roads and transportation

- Carts and roads are important parts of the simulation.
- Players explicitly build roads.
- Carts use pathfinding to choose routes.
- A cart is not required to stay on constructed roads: if an informal route is more efficient, it can travel across the terrain and form or follow a track.
- Players can upgrade and maintain informal tracks.
- Roads, tracks, and desire paths are lines with nodes. Players can draw, upgrade, and edit roads (see 4.2).
- Transport cost is a constant cost for each unit of travel time, paid by the buyer. Carts choose the fastest route. Desire paths are faster than open ground, and roads are faster than desire paths.
- The family that builds or upgrades a road owns it and pays a monthly maintenance cost. Unpaid roads decay back to tracks.

## 16.3 Historical inspiration versus gameplay

The discussion of medieval roads is inspiration, not a commitment to reproduce historical institutions. Roads could historically emerge through repeated use and be maintained through a mixture of local obligations, community action, landholder support, and town investment. In the game, the important design decision is that the player has direct control over building roads. The historical details do not need to become a separate tax, labor-obligation, or governance simulation in the prototype.

## 16.4 Layout and land

- There is no grid, no fixed plots, and no Wave Function Collapse.
- Buildings are placed freely. Their footprints snap to roads and neighbors and deform into polygons (usually four sides, up to six).
- There is no land purchase. Land that nobody owns is free. Each building has a one-time construction cost and a monthly land tax to the lord.
- Families buy and sell buildings, not land.
