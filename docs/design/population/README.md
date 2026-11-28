# Population

**Status:** Decided for housing, jobs, wages, purchases, arrival and departure, people instead of households, no life cycle, simulated people, and people that the player does not need to manage. House capacity, houses that merge, height upgrades, rent, choice rules, needs, the outside wage, arrival rate, schedule, the visible state of a person, the revised worker skills (not in V0), and skill levels are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), section 8.3.
**Technology:** [pathfinding-and-agents](../../tech/pathfinding-and-agents/README.md).
**Visual:** [people-and-carts](../visual/people-and-carts/README.md).

## Purpose

Define the people of the city: where they live, where they work, what they buy, and how they move through the city.

## Decisions

### People, not households

- There is no household unit (no families of parents and children). The game simulates individual people.
- Each person has one home (a place in a house) and at most one job. Each person is one agent on the streets.
- A house has a capacity: a number of people.
- The game and the docs say "people" or "person". They do not say "adults".
- **Reasons:** simpler to simulate and to understand. The number of agents equals the number of people, so performance and readability stay under control.
- **Replaces:** the household as the unit that rents, works, and buys, and the earlier proposal "one worker for each household".

### No life cycle

- People do not age, get sick, have children, or die.
- The population changes only through arrival and departure.
- **Reasons:** a life cycle interrupts production with events that the player must manage (for example, replace a dead worker), and it adds no interesting decision.
- Family members are different (later, see [families](../families/README.md)).

### People are simulated, not managed

- The player manages businesses and the family. The player does not need to manage people: automation handles them.
- The only control over an individual person is a lock into a role at work (see [businesses](../businesses/README.md)). From V1, a lock costs administration (see [families](../families/README.md)).
- There are no other actions on individual people: no orders, no training, and no personal bonuses.
- The player can select any person and see the state of that person. That state is a sample of the results of the family's decisions: wages, rents, locations, and the supply of bread.
- Panels and map modes show people mainly as quantities: workers in each role, tenants in each house, mood in each area.
- People have no personal traits that change which work they like or do well.

### Growth

- The city grows in response to economic activity: workers need housing, people need food and goods, businesses need workers, and roads become more important.
- This creates a feedback loop between economic growth and urban growth.

### Housing is a business

- Any family can build and own houses. People rent a place in a house from it.
- A person chooses a home by rent, quality, and distance to work.
- Housing grows with no special system: families, including AI families, build housing when rents are high.
- A family can specialize in housing. Its investments help some industries more than others, because the location of housing affects where workers are available.

### People choose their own jobs

- Landlords only collect rent. They do not control where their tenants work.
- A person chooses an employer by wage and commute distance. Later, skilled people also consider the employer's guild relationship (see [guilds](../guilds/README.md)).
- Housing near a business helps that business get workers, but rivals can still hire those tenants.
- **Rejected:** houses that produce labor as a good and sell it to businesses. A family with most of the housing could then stop its rivals from getting workers. Historically, landlords also did not control where tenants worked.

### Wages

- Each business sets its own wage.
- By default, the wage adjusts automatically: it increases when the business cannot fill its jobs, and decreases when many people apply.
- Players can set a wage manually.

### Purchases

- People earn wages, pay rent to their landlord, and buy goods with the rest.
- A person buys goods, for example bread and furniture, directly from the businesses that make them.
- A person chooses where to buy with the same evaluation that businesses use (see [trade](../trade/README.md)).
- The landlord does not buy goods for its tenants.
- **V1:** shops and market stalls become a business type. A retail business buys from producers and sells to nearby people.

### Arrival and departure

- New people arrive when the city has empty places in houses and open jobs.
- A person leaves after some time without a job, a home, or enough food.
- People arrive and leave on the dirt road at the spawn point (see [initial-map](../initial-map/README.md)), so players see newcomers walk in.
- Population classes are not in V0.

### Simulated people

- People are simulated agents. They do for themselves what carts do for businesses: a person carries bread from the bakery to the home, as a cart carries timber from the sawmill to the furniture workshop.
- People collect goods themselves. Businesses do not deliver to people.
- Each person follows a daily schedule.
- People use the same pathfinding as carts, and their traffic also forms desire paths (see [roads-and-transport](../roads-and-transport/README.md)).
- Walking time counts in a person's choice of home, job, and seller.
- **A commute does not change production.** Every worker produces the same amount during the working day. A long commute only makes the worker less satisfied with the job, so the person looks for a closer job or home when one is available (see [time-and-pace](../time-and-pace/README.md)).
- People pay no money for walking.
- Players can watch the daily flows: people go to work and to the bakery in the morning, carts move between businesses during the day, and people go home in the evening.
- **Each person has a name.** The player can follow individuals, for example in the building panel: "Tom bakes, Jeff delivers".
- **At work, each person has a role** (for example baking or delivering). See [businesses](../businesses/README.md).

## Proposals

### Worker skills (not in V0)

**Proposed revision.** The earlier direction (Decided) had a skill for each role, a carting skill, and player locks that train specialists. With this revision, the player does not need to manage the skill of individual people (see "People are simulated, not managed").
- **One craft:** a person has a skill only in a craft. Each business type has one craft (a bakery is baking). Delivering needs no skill.
- **Automatic:** skill grows by practice while the person works in the craft. The player does nothing to train a person. A person who stays at a business for a long time makes it more productive.
- **The skill belongs to the person.** It stays with the person when the person changes to another business of the same craft.
- **Effects:** a higher skill makes production faster. A skilled person wants a higher wage and prefers a job in the craft. Later, a skilled person wants a better home (this needs house quality).
- **Levers of the family, all at the business level:**
  - The wage: skilled people go where the wage for their rank is good.
  - A stable workforce: people who stay become skilled.
  - A master at the business: apprentices learn faster.
  - Guild relations (see [guilds](../guilds/README.md)).
- **The panel shows the workforce as numbers,** for example 3 masters, 5 journeymen, and 12 apprentices. Each person still shows the rank when the player selects the person.
- No personal preferences for tasks, so specialization never blocks a production chain.

**Reasons:** training individual workers becomes tedious. Workers who are specialized and have personal preferences can block a production chain (a common problem in games such as Dwarf Fortress). Instead, good wages and good workplaces keep workers, and workers who stay become skilled.

**Replaces:** the earlier direction (skill for each role, carting skill, locks that train specialists).

**Alternatives:** no skills, only crafts (a person is a baker or not); the earlier direction.

### Visible state of a person

**Proposed.**
- **Mood:** one value from hunger, job satisfaction (wage and commute), and home satisfaction (rent and walking time).
- Mood is a summary. It has no effect of its own, because its parts already have effects (productivity from hunger, see [economy-math](../../tech/simulation-core/economy-math.md); moves and departures from satisfaction).
- When the player selects a person: name, mood with its reasons (for example "hungry", "long walk to work", "wage below other towns"), home, job, and role. Later: rank.
- A house panel shows the mood of its tenants. A business panel shows the mood of its workers.
- A map mode shows mood by area (see [map-modes](../visual/map-modes/README.md)).
- Low mood warns that the person will soon leave the job, the home, or the city.

**Reasons:** the player sees the results of the family's decisions in the people, without managing them.

### Houses that merge

**Proposed.**
- A house is small: a free-placed footprint of about 1 × 1 storey unit. There is no grid (see [city-and-placement](../city-and-placement/README.md)).
- When houses of the same family snap to each other, they merge automatically into one building. The owner can keep a house separate.
- Houses of different families never merge. A rival's house splits a row into separate buildings.
- Each house keeps its own footprint. A merged building is a group of houses.
- The houses of one merged building can have different heights.
- A merged building pays less land tax for each house than separate houses (see [businesses](../businesses/README.md)), and it can get more rent.
- Demolition and sale: the whole building, or one house at an end of it. The building then splits.
- A merged building looks like one building (see [building-generation](../visual/building-generation/README.md)).

**Reasons:** merging gives economies of scale to a family that builds its houses together. Families then build housing districts, not single houses all over the city. A rival can split a district with its own houses.

**Alternatives:** visual merging only, with each house as a separate unit (as row houses in Cities: Skylines II, or burgage plots in Manor Lords); a merge as a player action with a construction cost.

**Replaces:** the earlier proposal of one 2 × 2 house type with space for 2 households.

### Height upgrades

**Proposed.**
- The owner can add a storey to a house. The maximum number of storeys is in [building-generation](../visual/building-generation/README.md).
- An upgrade has a large up-front cost: mostly timber, plus money for labor.
- Early in the game, land is free and plentiful. A new small house then costs less for each new resident than an extra storey, so families sprawl.
- Later, land near jobs and roads becomes scarce, and walking time counts in the choice of home. The land tax depends on the footprint (see [businesses](../businesses/README.md)), so an extra storey adds residents with no extra land tax. Then upgrades pay.

**Reasons:** the change from sprawl to density comes from existing rules (land tax by footprint, walking time), not from a special mechanic.

### Homes next to workplaces

**Proposed.**
- Houses and businesses stay separate buildings, and the owner manages them separately.
- A house can join a business, for example a bakery (see [building-generation](../visual/building-generation/README.md)). The player then sees the baker's home and the bakery as one group.
- No special rule connects them. Walking time already counts in the choice of job and home, so a house next to a bakery is attractive for the bakery's workers. A family learns to build homes next to its businesses.

**Reasons:** in medieval towns, most craftsmen lived above or behind their workshop, and millers lived next to the mill. Commutes were almost zero. The game gets the same result from the existing rules.

**Ideas to make it fun (not decided):**
- **Rent premium near jobs:** homes next to busy workplaces fill first, so their landlords can ask for more rent. A map mode can show rents.
- **Visible commutes:** short commutes make quiet streets; long commutes make crowded roads and desire paths. The player sees the cost of housing far from work.
- **Workers' quarters as a strategy:** a family builds houses next to its own workshops. Its workers can still work for rivals (see "Households choose their own jobs"), but the location helps the family's businesses to find workers.
- **Visual identity:** a house joined to a business uses the same materials and roof as the business, so a family's workshop and homes look like one compound.

### Rent

**Proposed.** Rent is for each person. It works like sales pricing (see [trade](../trade/README.md)):
- **Automatic (default):** the rent increases when the house is full and people look for homes, and decreases when places stay empty.
- **Manual:** the landlord sets a fixed rent.

### Choice rules

**Proposed.**
- A new person arrives only when both an empty place in a house and an open job exist.
- The person chooses a job by wage and commute, and then a home by rent and walking time to that job.
- **Job satisfaction** decreases with a lower wage and a longer commute.
- Every 5 in-game days, each person reviews the job and the home. The person changes only when the new choice is clearly better (at least 10%).

**Reasons:** the threshold prevents people from moving back and forth.

### Needs and budget

**Proposed.**
- Each person eats one bread each day, and buys one or two days of bread at a time.
- Rent is paid monthly. The rest of the wage becomes savings.
- When savings are larger than the price of furniture, the person buys furniture (see [economy](../economy/README.md)).

### Departure rules

**Proposed.** A person leaves the city after 3 in-game days without a job or without bread. If the person loses the home (for example by demolition), the person looks for another home and leaves if there is none within 1 day. A person also leaves when the wage is too low (see "Outside wage").

### Outside wage

**Proposed.**
- Other towns pay an outside wage. In V0, it is one fixed number.
- A person leaves the city when the wage stays below the outside wage for some time (prototype: 30 days).
- More newcomers arrive when the best open wage is higher than the outside wage (see [economy-math](../../tech/simulation-core/economy-math.md), V0 baseline).
- Later, each city has its own wage level, and people move to the city with better wages and conditions (see [inter-city](../inter-city/README.md)).

**Reasons:** the economic prototype uses this rule. It puts a floor under wages: a family that pays too little loses its workers to other towns.

### Arrival rate

**Proposed.** At most one new person arrives every 15 real seconds (at the slowest speed) while both an empty place in a house and an open job exist.

**Reasons:** a gradual arrival is visible on the road and does not fill the city in one moment.

### Skill levels

**Proposed (not in V0).**
- Three visible levels: apprentice, journeyman, master.
- A person has a level only in a craft (see "Worker skills").
- The level rises with time spent in the craft. A master at the same business makes the rise faster.

**Reasons:** three historical levels are easy to read as stars in the UI, and they match the guild terms.

### Daily schedule

**Proposed.**
- **Morning:** home → bakery (if bread is low) → work.
- **Work time:** at work, inside the building.
- **Evening:** work → home, via the bakery if that is shorter or necessary.
- **Night:** at home, for a few seconds only.
- Unemployed people stay at home and review job offers each day.
- Day phases: see [time-and-pace](../time-and-pace/README.md).

## Open questions

- Can a person change craft? Does the person then start again as an apprentice?
- How many people does a house hold for each storey? Decide after playtests.
- How does a merged building get more rent: higher quality for larger buildings, or another rule?
- Population classes and different needs for each class (later).
- Does a skill decrease when a person does not use it?
- How does a skilled person judge the quality of a home before house quality exists?
- Do people go inside buildings, or disappear at the door? See [people-and-carts](../visual/people-and-carts/README.md).
