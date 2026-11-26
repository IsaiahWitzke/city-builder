# Guilds

**Status:** Not in V0. Add after the prototype proves the core economy. The structure is Decided. Membership, splits, and rival guilds are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 9.2 (Guilds) and 11.

## Purpose

Define guilds as institutions that control access to skilled workers and influence the rules of commerce.

## Historical basis

- Guilds were associations of people in particular trades. They regulated practice, training, quality, and access to occupations. Some were politically powerful.
- Ghent, 14th century: weavers and fullers worked in different stages of the cloth industry and had conflicting interests. Their disputes included strikes and violent clashes. Businesses can depend on each other and still have competing interests.
- Construction used specialized crafts: stonemasons, carpenters, blacksmiths, glaziers, tilers, and roofers. These trades could take part in large construction projects.
- Journeymen's brotherhoods in German and French towns could boycott a master or a whole town. Their members then refused to work there.

## Decisions

### Role

- Players do not control guilds. Players control families that own businesses in many industries.
- Guilds are institutions that influence the rules of commerce and professional activity.
- Guilds control access to skilled workers. A family with good guild relations hires skilled workers easily. A family with bad relations has difficulty.

### Structure

- Workers gain skills by practice (see worker skills in [population](../population/README.md)). A worker with a high skill in a trade (weaver, miller, carpenter) is a skilled worker of that trade.
- At first, each skilled trade has one guild.
- Each family has a relationship value with each guild.
- A skilled worker compares wage, commute distance, and the employer's guild relationship when it chooses an employer.
- Draft math for skills, ranks (apprentice, journeyman, master), and wages for each rank: [economy-math](../../tech/simulation-core/economy-math.md), section 14.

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

- The relationship is a soft gate, not a hard gate. A bad relationship makes skilled workers more expensive and slower to hire. It never makes them impossible to hire.
- Reason: a hard gate could lock a family out of an industry permanently.

### Entry paths for new families

Without entry paths, the first family in an industry keeps it permanently: it has good relations, so it gets the workers, and rivals cannot get workers to build relations. A new family can enter an industry by:
- **Paying more:** higher wages compensate for a bad relationship.
- **Donating:** fund the guild hall, a feast, or a chapel.
- **Using non-guild workers:** unskilled or foreign workers are less productive, and the guild relationship gets worse. This creates the historical strikebreaker conflict.
- **Training its own workers:** apprentices slowly become skilled workers through practice, faster with a master at the same business (see [population](../population/README.md)).

## Future ideas

- **Family membership and leadership (not in V1).** Families could join or lead guilds. In Florence, guild membership was necessary to hold public office, and the Medici belonged to the bankers' guild. This connects guilds to politics (see [politics-and-rivalry](../politics-and-rivalry/README.md)).
- **Rival guilds.** Masters who are unhappy with their guild split off and form a rival brotherhood. Families with bad relations with the old guild can hire from the new one. This lets a rival family break an incumbent's control of skilled labor.

## Proposals

### Membership and leadership

**Proposed (later).**
- A family can join a guild when it owns at least one business of that trade. Members pay monthly dues.
- The leader is the member family with the highest relationship multiplied by the number of guild workers that it employs.
- The leader influences the guild wage and the guild's position in council votes.

### Rival guild splits

**Proposed (later).** A rival guild forms when the average relationship between the guild's workers and the leading family stays below a threshold for several months, and another family pays to sponsor the new guild.

### Competition between rival guilds

**Proposed (later).** A skilled person joins the guild whose member employers offer the best combination of wage and commute. Members move between guilds slowly, so a split does not empty a guild in one day.

## Open questions

- Which trades have guilds first?
- Does a builders' guild control construction labor (see [businesses](../businesses/README.md))?
