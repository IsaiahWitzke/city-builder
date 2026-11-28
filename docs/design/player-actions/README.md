# Player Actions and Game Loop

**Status:** Decided for one set of actions for human and AI families, actions while paused, and the same information for the AI. The action layers, command rules, the player loop, and the goods overview are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** design discussion, 2026-11-27. The actions come from [businesses](../businesses/README.md), [trade](../trade/README.md), [population](../population/README.md), [roads-and-transport](../roads-and-transport/README.md), [city-and-placement](../city-and-placement/README.md), [families](../families/README.md), and [time-and-pace](../time-and-pace/README.md).
**Technology:** [client-server](../../tech/client-server/README.md), [ai-families](../../tech/ai-families/README.md), [ui](../../tech/ui/README.md).
**UI:** [ui](../ui/README.md).

## Purpose

List every action that a family can do in V0, and who does it: the player, the automation, or the AI. Describe the loop of the player at different time scales. This document is the input for the UI panels, the AI, and the commands in `protocol` (see [Technical Architecture](../../tech/README.md), section 2.4).

## Decisions

### One set of actions

- Human families and AI families have the same actions and the same rules (see [families](../families/README.md)).
- Each action in this document is one command. The UI and the AI send the same commands.

### Actions while paused

- All actions work while the game is paused (see [time-and-pace](../time-and-pace/README.md)).

### The AI has the same information

- An AI family sees the same data as a human family. It sees only the public data of rival businesses (see the visibility proposal in [businesses](../businesses/README.md)) and its own trade with them.
- **Effect:** the AI cannot use the private profit of a rival to value a business. Data that the AI needs for an investment (for example, which goods are short) must also be visible to the player. See "Goods overview".

## Proposals

### Three layers of actions

**Proposed.** The actions have three layers. The layer shows who does the action in each situation:
- **Strategic:** the player or the AI. Nobody does these actions for a disconnected family.
- **Operational:** the automation by default. The player or the AI can set a family policy or a business override (see "Levels of control" in [businesses](../businesses/README.md)). Policies and overrides use administration (see [families](../families/README.md)).
- **Session:** any player.

Who acts in each situation:
- **Player connected:** the player does all actions. The automation does the operational actions that the player did not override.
- **Player disconnected:** the automation continues. No strategic actions (see [families](../families/README.md)).
- **AI family, or AI takeover:** the AI does the strategic actions. The automation does the operational actions, and the AI can override them.

**Reasons:** this follows the existing rules for disconnection and AI takeover. The automation is one system for all families. The AI only adds the strategic layer and the overrides.

### V0 action catalog

**Proposed.** The status of each action is the status in its source document.

**Strategic: buildings**
- **Place a building:** a building type, a position, and a rotation. The result is a construction site. The family pays the money for labor. The site buys timber through procurement (see [businesses](../businesses/README.md)).
  - To make a business larger, the family places a building of the same type next to it. There is no separate action (see "Businesses that merge" in [businesses](../businesses/README.md)).
- **Cancel construction.**
- **Demolish:** a building, or one house at an end of a merged building.
- **Add a storey** to a house (see height upgrades in [population](../population/README.md)).
- **Keep separate:** a house does not merge with the houses next to it (see [population](../population/README.md)).
- To get more administration, the family places a counting house (see "Sources of administration" in [families](../families/README.md)). There is no separate action.

**Strategic: management**
- **Hire or dismiss a steward** for a business (see "Stewards" in [families](../families/README.md)).

**Strategic: roads**
- **Draw a road** on free land, desire paths, tracks, and own roads.
- **Upgrade** a desire path or a track to a road.
- **Edit an own road:** add a node, move a node.
- **Remove an own road.** The road becomes a track.

**Strategic: business market**
- **List a business for sale** with an asking price. **Change** the price. **Remove** the listing.
- **Make an offer** for any business, listed or not. **Withdraw** an offer.
- **Accept, counter, or decline** an offer.

**Operational: one business** (business overrides; with no override, the business follows the family policies and the automation)
- **Sales price** for each output: automatic, fixed, or minimum. For automatic: the margin.
- **Procurement** for each input: automatic, or one manual supplier. A construction site has the same action.
- **Wage:** automatic or fixed.
- **Rent** (houses only): automatic or fixed.
- **Role targets:** a minimum number of workers for a role (see [businesses](../businesses/README.md)).
- **Trade restrictions:** override the family policy, prohibit trade with a business, or limit trade to selected partners.

**Operational: the family** (family policies)
- **Targets** for many businesses, for example a bread price for all bakeries, or a wage 10% above the town average. The manager of each business moves toward the target (see "Levels of control" in [businesses](../businesses/README.md)).
- **Family defaults** for the margin, procurement, wage, and rent modes.
- **Buying preference** for each family, as a percentage.
- **Block** a family.
- **Price modifier** for each family, in coins (see "Prices for each family" in [trade](../trade/README.md)).

**Session**
- **Pause, resume, change the speed.**

**Not actions:** selecting a building, a person, or a cart, opening panels, map modes, and notifications. They change only the client, not the state of the game.

### Preconditions

**Proposed.**
- A family can act only on its own buildings, businesses, and roads. The exceptions are offers, and the policies about other families.
- While the treasury is negative, a family cannot place a building, add a storey, draw or upgrade a road, or make an offer (see "Negative treasury" in [families](../families/README.md)). All other actions stay available, so the family can sell, demolish, and change prices and wages to recover.
- The server checks each command. If the server refuses a command, the UI shows the reason, for example "the corner angle is too sharp" or "the treasury is negative".
- A change to a policy or an override costs nothing. Only an active policy or override uses administration (see [families](../families/README.md)), so a player can adjust freely during a pause.

### Commands while paused

**Proposed.**
- The server applies a command immediately, also while the game is paused. For example, a placed building becomes a construction site at once, and all players see it.
- Nothing progresses while the game is paused: no goods arrive and no production occurs.
- When two players act on the same thing, the first command that the server receives wins. The server refuses the second command with a reason, for example "this land is no longer free".

**Reasons:** each player sees the plans of the other players during the pause, so players can plan together. Conflicts have a simple rule.

**Alternatives:** the server keeps the commands in a queue and applies them when the game continues (players do not see the other plans, and conflicts appear only after the pause).

### The player loop

**Proposed.** The player plays at three time scales:
- **Seconds: watch.** Carts and people move. The player decides nothing. This is the result of the earlier decisions (pillar 2, "The economy is visible").
- **About one day: react.** A notification shows a problem or a chance, for example a missing input, unsold stock, open jobs, or a received offer. The player inspects the building. The player accepts the automatic result, or overrides it with an operational action.
- **About one month: plan.** The monthly costs and the finances show the results. The player looks for chances in the goods overview and in the business market. Then the player builds, buys, sells, demolishes, or builds roads. The player also decides where to use the administration of the family: on policies, on overrides, or on stewards.

**First minutes of a game:** the family has money only (see [initial-map](../initial-map/README.md)). The player looks at the village and at the goods overview. The first decision is to build a business, or to buy one from an AI family.

**Risk:** the automation does most of the operational actions. The time between two investments can then have no decisions. Administration helps a small family, because good overrides give it an advantage over automation. The economic prototype must measure how often a useful decision is available (see "Open questions").

### Goods overview

**Proposed.**
- A new panel, opened from the Market button in the HUD (see [ui](../ui/README.md)). It is a second part next to the business market.
- For each good:
  - All sellers in the city, with the owner and the sales price. These data are public.
  - The buying and selling prices of the external merchant.
  - The quantity that the city imported from the external merchant last month, and the quantity that it exported.
- The player sees which goods are short (large imports) and which goods are in surplus (large exports). These are the chances for an investment.
- The AI uses the same data for its investments (see "The AI has the same information").

**Reasons:** a player must know where the chances are before an investment. The building panels show one building only. There is no central market price (see [trade](../trade/README.md)), so the city needs one place that shows all prices for a good.

**Alternatives:** a map mode for each good, with sellers and prices on the map; no overview (the player inspects each building).

## Later (not in V0)

- Actions on individual people: mentor pair, personal bonus or board and lodging, keep a worker (see "People-level actions" in [population](../population/README.md)).
- Purchase budgets and inventory targets (see [businesses](../businesses/README.md)).
- Trade agreements between families (see [trade](../trade/README.md)).
- Warehouses, and hiring a carter business (see [businesses](../businesses/README.md) and [roads-and-transport](../roads-and-transport/README.md)).
- Council, influence, and hostile actions (see [politics-and-rivalry](../politics-and-rivalry/README.md)).
- Actions of family members, for example a marriage or a council seat (see [families](../families/README.md)).
- Actions between cities (see [inter-city](../inter-city/README.md)).

## Open questions

- **Events and notifications:** which events exist, which events make notifications, and how many notifications does the HUD show at one time (see [ui](../ui/README.md))? Does the game pause automatically on some events? This document lists no events.
- **Decisions between investments:** are there enough useful decisions in the "react" time scale? Test: add the strategic actions as commands to the economic prototype, and record how often a useful decision is available.
- **Preview of an effect:** when the player changes a value, the UI shows the effect on cost or profit (see [ui](../ui/README.md)). Does the server or the client calculate this estimate? How accurate must it be?
- **Price rule:** the economic prototype uses a price that follows stock and unmet demand, not cost-plus (see [economy-math](../../tech/simulation-core/economy-math.md)). If the game uses that rule, the "margin" setting of the sales price changes.
- **Cancel construction:** does the family get back the money and the goods? Is there a free cancel before goods arrive, so a player can correct a mistake during a pause?
- **AI takeover:** does the AI keep the overrides of the player (see [ai-families](../../tech/ai-families/README.md))?
- **Administration in V0:** is administration in V0 (see [families](../families/README.md))? If not, policies and overrides in V0 have no upkeep.
- **Administration capacity:** when a new policy or override needs more administration than the family has, does the server refuse the command, or does the newest control stop (see "Costs of control" in [families](../families/README.md))?
- **Quantities in the goods overview:** are the imports and exports of the whole city public? Is the unmet demand also public?
- **Planning together:** while the game is paused, do players see the pointers or the selections of the other players?
