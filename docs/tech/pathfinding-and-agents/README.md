# Pathfinding and Agents

**Status:** Stub.
**Parent:** [Technical Architecture](../README.md).
**Design:** [roads-and-transport](../../design/roads-and-transport/README.md), [trade](../../design/trade/README.md), [population](../../design/population/README.md).

## Purpose

Describe how agents select routes and move through the city. There are two types of agent:
- **Carts** move goods between businesses (see [trade](../../design/trade/README.md)).
- **People** walk from home to work and to the businesses where they buy goods, on a daily schedule (see [population](../../design/population/README.md)).

## Scope

In scope:
- Route cost model for roads, tracks, and open ground. Carts and people use the same pathfinding (see [population](../../design/population/README.md)).
- Points where an agent leaves and joins the road network.
- Cart dispatch, capacity, loading, and unloading.
- Daily schedules for people (for example, home → bakery → work → home).
- People enter and leave buildings through the building door.
- Goods that people carry (for example, bread from the bakery to the home).
- Delivery trips by the seller's workers (trips in a day, delivery fee from travel time), and walking time for people (see [roads-and-transport](../../design/roads-and-transport/README.md), [trade](../../design/trade/README.md), and [population](../../design/population/README.md)).
- Traffic data for desire-path formation ([road-network](../road-network/README.md)).
- Route updates when roads change.
- Performance with many people and carts.

Out of scope:
- Road graph data model ([road-network](../road-network/README.md)).
- Supplier selection ([ai-families](../ai-families/README.md), [simulation-core](../simulation-core/README.md)).
- Appearance of people and carts ([people-and-carts](../../design/visual/people-and-carts/README.md)).

## Open questions

- Algorithm for off-road travel (for example, navigation mesh, visibility graph, or cost grid)?
- Congestion: does it exist, and does it change route choice?
- Do we cache routes? Most commutes repeat each day, so a cache can save much work. When do we calculate a route again?
- Do people walk at night, or stay at home?
- Do warehouses distribute goods automatically?
- Who owns carts: the seller, the buyer, or a separate transport business?
