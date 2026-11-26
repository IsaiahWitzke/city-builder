# Politics and Rivalry

**Status:** Not in V0. The direction is Decided. Institutions, public infrastructure, influence, and escalation limits are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 2.2, 4.1 (Zones of control), 8.1, 8.2, 9, and 14 (Politics, City Building).

## Purpose

Define how families compete through political influence and, as a last escalation, through hostile actions.

## Historical basis

- **The Medici of Florence** gained great wealth through banking and commerce, built relations with influential people, and became the dominant political family. In 1433 Cosimo de' Medici was arrested and exiled. In 1434 he returned after the political balance changed, and the Albizzi and their allies were exiled.
- **The Pazzi conspiracy (1478):** members of the Pazzi family and their allies tried to kill Lorenzo and Giuliano de' Medici.
- **New market towns:** a lord could develop farmland into a market town, lay out streets and plots, offer plots to merchants and craftspeople, and collect rents and market fees. Example: Baldock in England, 12th century. This is not modeled.

## Decisions

### Direction

- Families compete through economic, political, and social influence. Economic and political competition is the main focus.
- Economic wealth creates opportunities for political influence. Political connections protect economic interests.
- Control of the government can be contested without conquest of the city.
- Political influence is relational, not a technology tree.

### Institutions

- **The lord:** collects land taxes (see [businesses](../businesses/README.md)) and can influence major city development. Land ownership and development permissions are not modeled. In V0, the lord's house is a landmark only.
- **The town council:** regulates everyday city affairs, influences markets and infrastructure, can grant or restrict privileges, and can be influenced by wealthy families. In V0, the council house is a landmark only.
- **Guilds:** see [guilds](../guilds/README.md).
- The balance between these institutions is open.

### Possible political actions

Families might:
- Lobby for favorable regulations.
- Get exclusive market privileges.
- Influence council members.
- Pay for public infrastructure.
- Sponsor religious or civic institutions.
- Form political alliances.
- Pressure external trade partners to avoid local rivals.
- Damage the relations of competitors (see relations in [families](../families/README.md)).

Example: a family that dominates the grain supply uses its influence to restrict new mill construction. A rival responds with a favorable trade agreement with an external supplier.

### Public infrastructure

- The council may need to be simulated for public infrastructure. Example: a family pushes the council to build a bridge in a part of town that favors it over its rivals.

### Future ideas

- **The lord as an autonomous entity (V2 or later)** with its own decisions. Families can influence it.
- **Building restrictions:** families with influence over the lord or the council restrict what their rivals can build.
- **Hostile actions:** when relations between two families become very bad, a family can raid a rival's building, for example with hired thugs. A raid is much easier to start from buildings that the attacker controls nearby (see zones of control in [city-and-placement](../city-and-placement/README.md)). A building surrounded by an enemy's zone of control is therefore at risk, which gives its owner a reason to sell or abandon it.
- **Violence** can exist as an escalation mechanic, but it is not the focus.

## Proposals

### Representation of the council

**Proposed (later).**
- The council has a fixed number of seats.
- Families get seats from influence. Influence comes from wealth, donations to civic institutions, and guild leadership.
- The council votes on proposals: tax changes, building restrictions, market privileges, and public works.

### Public infrastructure

**Proposed (later).**
- The council proposes a project, for example a bridge, with two or three possible locations.
- Families contribute money. The location with the most money wins.
- The project is built as a construction site that buys goods (see [businesses](../businesses/README.md)). Nobody owns it, and the council pays its maintenance from taxes.

**Reasons:** families compete for location with money, which connects politics to the spatial game.

### Loss of influence

**Proposed (later).** Influence decreases slowly without donations or seats. Exile is a rare council vote that removes a family's seats and influence for some time. It does not remove its businesses.

### Limits of escalation

**Proposed (later).**
- Hostile actions damage property or steal goods. They do not kill family members, because families have no simulated members.
- A raid needs very bad relations and controlled buildings near the target.
- The target can defend with guards (a cost) or with good relations with the council.

## Open questions

- Which institution comes first after V0: the council, the lord, or guilds?
- Can political influence be lost completely?
- How far can conflict escalate?
- Tolls on roads as a council privilege (see [roads-and-transport](../roads-and-transport/README.md))?
