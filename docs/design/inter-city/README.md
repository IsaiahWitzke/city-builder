# Inter-city

**Status:** Exploration. Not in V0 or V1. All items are Proposed or Open.
**Parent:** [Game Design](../README.md).
**Source:** design discussion, 2026-11-27.
**Related:** [trade](../trade/README.md) (external trade), [politics-and-rivalry](../politics-and-rivalry/README.md) (council, lord, hostile actions), [families](../families/README.md) (ambitions, a family that is too powerful).

## Purpose

Explore what happens after a family becomes powerful in its city: a world of other cities and polities that trade, compete, make treaties, and fight.

## Conflict with the root scope

The root document decides **"One city, not a kingdom"** ([Game Design](../README.md), section 4). Other towns are abstract trade partners only. This document goes past that decision. If it is accepted, section 4 needs a revision. Until then, the root scope stays as it is.

## The idea

### A world that runs without the player

- The world has many cities. They belong to polities, for example republics, kingdoms, and trade leagues.
- The AI controls the polities. It simulates them all the time, even where the player cannot see them, as in Europa Universalis IV and Crusader Kings III.
- **Fog of war:** a family knows nothing about a region until it has presence there, for example trade, businesses, or agents.

### Micro control, macro influence

- A family never controls a polity directly. It acts at the micro level: businesses, trade, donations, council seats.
- Micro actions influence macro decisions, for example taxes, tariffs, embargoes, war, and peace. The AI makes those decisions, and families push on them.
- To change a polity, for example to make a region a republic, a family must hold influence in many cities of that region. This costs much time and money.

### Polity types

Each polity type has advantages and risks. Example:
- **Republic:** very good for business. Usually small. It is protected only when it is in a trade league, so larger neighbors often overrun it.
- This makes a high-risk, high-reward choice: a family can make much money there, but a random war between AI polities can destroy its assets.

Other types (autocracy, kingdom, trade league) are Open.

### City government

A city has one of two forms of government:
- **Council:** a group of families shares power (see [politics-and-rivalry](../politics-and-rivalry/README.md)).
- **Autocracy:** one family holds all the power.

A family can change the form of government. For example, when all council seats belong to one family, the city becomes an autocracy of that family.

### Who acts

- **Families** trade with other cities and own assets in them.
- **Cities** set policy: tariffs, embargoes, and treaties. The government of the city (council or autocrat) decides.

### Interactions

- **Trade:** import, export, and long-term contracts.
- **Economic rivalry:** competition for the same export markets, and price wars.
- **Diplomacy:** relations, treaties, embargoes, and tariffs.
- **Conflict:** raids, blockades, and war.
- **Migration:** people move to the city with better wages and conditions. In the city stage, the outside wage represents the other towns (see [population](../population/README.md)).

### Mercenaries and private armies

- A family can hire armies to protect its assets in an unstable region.
- When an army marches through, a protected family keeps most of its goods and buildings (for example 80–90%). An unprotected family can lose everything.
- Protection is a running cost. A family pays it until the region becomes stable or until the family leaves.

Historical basis: Italian city-states hired condottieri (mercenary captains).

## The layer problem

The game already has these layers:
1. People and workers.
2. Businesses.
3. The family.
4. The city.

The inter-city game adds a fifth layer. Two risks:
- **Player overload:** too many layers to think about at the same time.
- **Computational cost:** full simulation of people and carts in many cities is too expensive.

### Stages

**Proposed.** The game has stages, as in Spore. Each stage collapses the layer below it into automation.
- **City stage (the current design):** the player manages businesses, workers, roads, and the council.
- **World stage:** the home city runs on automation (the same automation as for a disconnected family, see [families](../families/README.md)). The player manages cities, trade between cities, influence on polities, and armies.
- The player can go back to the city view at any time. Automation is the default, not a lock.

**Reasons:** the player works with about two layers at one time. The existing automation already does most of this work.

**Alternatives:** all layers active at the same time (too much); a separate game.

### Level of detail in the simulation

**Proposed.**
- A city that a family is active in gets the full simulation: people, carts, and roads.
- All other cities get an aggregate simulation: population, output, prices, stability, and government. This is similar to provinces in Europa Universalis IV.

**Reasons:** the cost grows with the number of cities that families are active in, not with the size of the world.

## Unlock and goals

- There is still no formal win condition (see [Game Design](../README.md), section 4).
- "Winning" the city is a feeling, as in Europa Universalis IV: for example, a family owns most of the town, or it holds all the council seats and the city becomes its autocracy.
- **Proposed:** that milestone unlocks the world stage. Up to that point, the world is the external merchant only.

### Game modes

**Proposed.**
- **City mode:** the current game. The world stage never unlocks.
- **Dynasty mode:** the world stage unlocks at the milestone.

**Reasons:** the city game and the inter-city game are almost two different games. Some players want only the city game.

### A bridge from the city stage

**Proposed.** Before the world stage exists, the external merchant can represent named towns (for example, logs come from one town and grain from another). This prepares the player for the world without a new layer.

**Alternatives:** keep one anonymous external merchant until the world stage.

## Open questions

- What exactly is the unlock milestone: city size, family size, or a political milestone?
- **Multiplayer:** when one family unlocks the world stage, what happens to the other human families in the same city? Do they unlock it too, stay in the city stage, or compete for the same milestone?
- Can a family own businesses in many cities? If yes, is each city fully playable, or does a family hold abstract branches (as Medici bank branches)?
- Can human families start in different cities of the same world?
- Can a family member manage the family's businesses in another city (see family members in [families](../families/README.md))?
- How does a family lift the fog of war in a region?
- Can a war between AI polities reach the home city? If yes, what does it destroy?
- How do the costs and limits of mercenaries work?
- Does the world stage help with the problem of a family that is too powerful (see [families](../families/README.md))? For example, the dominant family moves its attention to the world, and smaller families get space in the city.
- Which polity types exist, and what are their advantages and risks?
