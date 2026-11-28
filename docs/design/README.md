# Game Design

**Status:** Root document. Each decision in this tree has a status:
- **Decided:** approved.
- **Proposed:** a suggestion that needs approval. It has reasons and alternatives.
- **Open:** no choice yet.

This tree is the authority for the game design. [design-exploration.md](design-exploration.md) is the original exploration. It is frozen, and this tree replaces it. The technical design is in [docs/tech](../tech/README.md).

---

## 1. Vision

**Decided.**

A multiplayer medieval city-building and economic simulation. Each player controls a merchant family that builds an economic empire in one shared city that changes over time.

Players build on free land, construct buildings, operate businesses, set trade preferences, and compete for economic and political influence. Players can cooperate to develop the city, compete for its best locations, or use their economic power against their rivals.

The game combines:
- City builders: players construct and expand a city.
- Economic simulations: businesses, production chains, supply, demand, and trade.
- Grand strategy games: influence, alliances, and political relations.
- Dynasty simulations: a family's wealth and influence grow over time.

**Central fantasy: build a family empire, and watch the city grow around it.**

## 2. Terminology

- **Family:** a playable entity. A family owns businesses, buildings, roads, and a shared treasury. A human player or the AI controls it. In V0, the family's own home and its members are not simulated (later: family members, see [families](families/README.md)).
- **Person:** a simulated individual who lives in a house, works for a business, buys goods, and walks through the city. A house has a capacity in people. People replace households. People do not age, have children, or die (see [population](population/README.md)).
- **Business:** an economic entity in a building, owned by one family. A house is also a business.
- **Cart:** a simulated agent that moves goods between businesses.
- **Desire path, track, road:** lines that people and carts travel on. Desire paths and tracks form from traffic. Families build roads.
- **External merchant:** a business of an external AI family that imports and exports goods at the map edge.
- **Coins:** the only currency. It is generic, not a historical currency. Coins are also the only resource: there is no second currency. Administration, the capacity for manual control, is bought with coins (see [families](families/README.md)).
- **V0:** the first prototype. **V1:** the first version after V0.

## 3. Design pillars

**Decided.**

1. **Simulate only what makes interesting decisions and visible consequences.** The game does not try to simulate everything.
2. **The economy is visible.** Goods move on carts and people walk to work. The player sees the result of each business decision.
3. **The city is the result of player decisions.** It is not a backdrop.
4. **Families depend on each other and compete.** A family can depend on a rival's timber and compete with it in furniture at the same time.
5. **Detail without micromanagement.** Automation is the default, and it does not hide the simulation. Automation is less efficient than good manual control, but it never collapses. Manual control costs administration, which the family buys with money, so micromanagement helps a small family and does not scale (see [families](families/README.md)). People are visible, but the player does not need to manage them (see [population](population/README.md)).
6. **A calm pace.** The game is real time, but pausing is a normal way to play. Players can pause, talk, plan, place buildings, and change settings before they unpause (see [time-and-pace](time-and-pace/README.md)).
7. **Historical inspiration, not historical accuracy.** Interesting mechanics come first.

A player should be able to look at the city and say:
- That warehouse exists because my family built it.
- Those carts carry goods from my sawmill.
- That neighborhood grew because I invested in housing.
- That bakery makes money because I chose the right suppliers.
- That rival family now competes with me for the timber trade.
- That new road exists because we convinced the council that it was necessary.

## 4. Scope and setting

**Decided.**

- **One city, not a kingdom.** Other towns exist outside the map as abstract trade partners (see [trade](trade/README.md)).
- **Setting:** medieval and Renaissance European towns, especially Florence and Ghent. Inspiration includes merchant dynasties, craft guilds, feudal land ownership, merchant banking, town councils, political patronage, and family rivalries. Most of these are inspiration only and are not modeled.
- **No formal winner or loser.** Families choose their own ambitions: the most wealth, control of an industry, a large part of the city, important supply chains, political influence, external relations, or prestigious buildings. See [families](families/README.md).

## 5. Core gameplay loop

**Decided.**

1. **Choose a location:** find free land, or buy an existing building or business.
2. **Construct or expand:** build workshops, houses, and other businesses.
3. **Set up supply:** set trade preferences, or assign suppliers manually.
4. **Operate:** set wages, get inputs, and produce goods.
5. **Transport:** sellers deliver goods through the city with carts.
6. **Sell:** set prices and deliver to the buyers that choose your business.
7. **Profit:** accumulate wealth.
8. **Reinvest:** expand, or enter new industries.
9. **Compete:** respond to rival investments, prices, and trade relations.
10. **Influence:** build economic, social, and later political power.

The actions of a family and the loop of the player at different time scales: see [player-actions](player-actions/README.md).

## 6. Versions

### 6.1 V0

**Decided.** V0 proves the economic simulation and the physical logistics. It tests if it is fun to watch goods move through the city, see businesses operate, and expand a family's economic footprint.

- One hand-made map with a small working village ([initial-map](initial-map/README.md)).
- Two or three human families, and several small AI families ([families](families/README.md)).
- Two production chains: grain → flour → bread, and logs → timber → furniture. Grain and logs are imported ([economy](economy/README.md)).
- One external merchant ([trade](trade/README.md)).
- Business ownership, and purchase and sale of businesses ([businesses](businesses/README.md)).
- Worker roles inside businesses, with automatic assignment and player locks ([businesses](businesses/README.md)).
- Construction sites that buy goods and pay for labor, and a monthly land tax ([businesses](businesses/README.md)).
- Housing as a business. People who choose homes and jobs, earn wages, buy goods, arrive, and leave ([population](population/README.md)).
- Simulated people with a daily schedule ([population](population/README.md)).
- Trade preferences, automatic and manual procurement, and sales prices ([trade](trade/README.md)).
- Physical deliveries: the seller's workers deliver, and the buyer pays a delivery fee that grows with travel time ([roads-and-transport](roads-and-transport/README.md)).
- Vector roads, desire paths, tracks, road ownership, and road maintenance ([roads-and-transport](roads-and-transport/README.md)).
- Free building placement with deforming footprints ([city-and-placement](city-and-placement/README.md)).
- Real-time simulation on a central server, about 5 real minutes for each in-game day ([time-and-pace](time-and-pace/README.md)).
- A disconnected player's businesses continue on automation ([families](families/README.md)).

### 6.2 V1 (planned)

- Shops and market stalls as a business type ([population](population/README.md)).
- Farms with fields that the player draws ([economy](economy/README.md)).
- Administration: manual control (overrides and locks) costs administration, which counting houses produce ([families](families/README.md)).

### 6.3 Not in V0

- Worker skills that grow by practice ([population](population/README.md)).
- Guilds and skilled labor ([guilds](guilds/README.md)).
- Politics: the lord as an autonomous entity, the town council, political influence ([politics-and-rivalry](politics-and-rivalry/README.md)).
- Hostile actions between families, for example raids ([politics-and-rivalry](politics-and-rivalry/README.md)).
- Trade agreements between families, and full external trade ([trade](trade/README.md)).
- Family reputation or relations ([families](families/README.md)).
- Family members: a head of the family, heirs, and succession ([families](families/README.md)).
- Merging families or coalitions ([families](families/README.md)).
- Woodcutters and forest use ([economy](economy/README.md)).
- Warehouses and abandoned buildings ([businesses](businesses/README.md)).
- Congestion ([roads-and-transport](roads-and-transport/README.md)).
- Procedural map generation ([initial-map](initial-map/README.md)).
- Other cities and polities, and play between cities ([inter-city](inter-city/README.md)).

## 7. Document tree

Game mechanics:
- [player-actions](player-actions/README.md): every V0 action of a family, who does it (player, automation, or AI), and the player loop.
- [time-and-pace](time-and-pace/README.md): real time, day length, calendar, pause, and game speed.
- [families](families/README.md): the family as the player, AI families, multiplayer structure, disconnection, AI takeover, administration, and family members.
- [city-and-placement](city-and-placement/README.md): the shared city, zones of control, building placement, footprints, and building states.
- [initial-map](initial-map/README.md): the V0 map and its starting village.
- [roads-and-transport](roads-and-transport/README.md): roads, desire paths, tracks, deliveries and delivery fees, road ownership, and maintenance.
- [businesses](businesses/README.md): business data, production, construction, land tax, demolition, the business market, and automation.
- [economy](economy/README.md): goods, production chains, raw materials, and specialization.
- [trade](trade/README.md): trade preferences, procurement, pricing, deliveries, and external trade.
- [population](population/README.md): people, housing, jobs, wages, purchases, skills, and simulated agents.
- [guilds](guilds/README.md): guilds and skilled labor (not in V0).
- [politics-and-rivalry](politics-and-rivalry/README.md): the lord, the council, influence, and hostile actions (not in V0).
- [inter-city](inter-city/README.md): a world of AI-run cities and polities, stages, and mercenaries (exploration, not in V0 or V1).

Presentation:
- [visual](visual/README.md): 2D or 3D, building appearance, roads and terrain, people and carts, camera, map modes, and art style.
- [ui](ui/README.md): screens and panels, with HTML wireframe mockups.

## 8. Cross-cutting open questions

- How do we prevent one family from becoming too powerful? See [families](families/README.md).
- Which data about a rival is visible? A proposal is in [businesses](businesses/README.md).
