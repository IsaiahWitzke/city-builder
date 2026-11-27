# Economy Math (draft)

**Status:** Draft for iteration. It is the plan for a Python prototype of the economic simulation.
**Parent:** [Simulation Core](README.md).
**Design:** [economy](../../design/economy/README.md), [businesses](../../design/businesses/README.md), [trade](../../design/trade/README.md), [population](../../design/population/README.md).

## V0 baseline (decided)

**Decided:** the rules and parameters of prototype round 5, as run in the `market-town-growth` scenario, are the rough economics for V0. Code: `prototypes/econ-sim` (`params.py`, `rules.py`, `step.py`). Results: `prototypes/econ-sim/report/report.html`, round 5. Over 5 seeds, that town grows from 16 to about 112 people in 360 days, with few people hungry and local prices within about ±40% of the reference price.

The rules (sections 4–8 give the details; where they differ, this list is the current state):
- **Production:** recipes and levels as in section 4. Storage capacity 40 for each good, 8 for furniture.
- **People:** individual adults. Nourishment and productivity as in section 5. A person leaves after 3 days hungry or without a job, or 30 days below the outside wage (3).
- **Labor:** the employment matrix $E$ (section 5.3), one fixed daily wage for each business (start 4).
- **Hiring:** every 10 days, on the 7-day average worker value at the marginal price (the export price if the business exported in the last 7 days). One worker more if the value is more than 10% above the wage and the workers are more than 90% busy; one worker less if the value is more than 10% below the wage.
- **Wages:** up while a job is open and a worker is worth more than the wage, by 2% a day, up to 10% a day when the worker value is far above the wage. Down by 1% a day only after 21 days of losses.
- **Arrivals:** newcomers each day = 1 + 4 × (best open wage ÷ outside wage − 1), at most 5. Only for jobs that pay at least the outside wage, and only when a home is free.
- **Prices:** section 8.1, reaction rate $\alpha = 0.05$, target stock 50% of capacity. Floor = merchant buy price (0.5 × reference), ceiling = merchant sell price (2 × reference). A seller at the floor exports its surplus.
- **Reference prices:** grain 0.25, flour 3, bread 2, logs 0.25, timber 1.9, furniture 50. Furniture is the export good: the merchant pays 25, and one costs about 21 to make. The town lives from this export.
- **Trade:** the buyer collects (section 6.6); businesses buy inputs on credit.
- **Rents:** section 8.3 (every 28 days, ±5%). People compare homes every 28 days.
- **AI families, closing:** a business closes when its value to its family (own profit + savings of sister businesses) is negative for 8 weeks in a row, after it is 60 days old. Demolition costs 25% of the building money.
- **AI families, building:** section 8.2. Every 7 days, the candidate with the shortest payback, if under 120 days, with a reserve of 100.
- **Land tax:** 0.5 a day for each business, 0.2 for each house (5 places).
- **Start town:** 4 families, 2 businesses of each type with mixed owners, 5 houses, 16 people.

**Not yet in the design docs:** buyer collects ([roads-and-transport](../../design/roads-and-transport/README.md) and [trade](../../design/trade/README.md) say the seller delivers), the price rule (trade says cost-plus), closing by family value, and the payback investor. Update those docs when the game design confirms these rules. The outside wage is now a proposal in [population](../../design/population/README.md).

## 1. Idea in one paragraph

The Python prototype runs in discrete steps (one day for now). The game itself simulates continuously; the daily model is an approximation for prototyping and balance, and the game is tuned to match it (section 11). The state is a few matrices: the stock of each good at each agent, the money of each family and person, who works where, and the nourishment of each person. One day applies the same order of operations: decisions, trade, wages, production, and costs. The matrices are only bookkeeping. The interesting part is the **decision rules** (section 8), so the prototype makes those rules easy to change.

## 2. Notation

Rows are goods. Columns are agents. A person is an agent, as a business is.

| Symbol | Shape | Meaning |
|---|---|---|
| $G$, $A$, $P$, $B$ | numbers | number of goods, agents, people, businesses ($A = B + P$) |
| $g$ | index | a good |
| $a$ | index | an agent (a business or a person) |
| $p$ | index | a person |
| $b$ | index | a business; in a trade, the buyer |
| $s$ | index | the seller in a trade |
| $f$ | index | a family |
| $S$ | $G \times A$ | stock: $S[g,a]$ = units of good $g$ at agent $a$ |
| $R$ | $G \times A$ | recipes: column $a$ = change of one production cycle (inputs negative, outputs positive) |
| $x$ | $A$ | production level today: how many cycles each agent runs |
| $c$ | $B$ | cycles for each full worker each day |
| $E$ | $P \times B$ | employment: $E[p,b] = 1$ if person $p$ works for business $b$ |
| $n$ | $P$ | nourishment of each person, from 0 to 1 |
| $d$ | number | nourishment lost each day |
| $k$ | number | nourishment gained for each bread eaten |
| $\phi$ | function | productivity curve: $q = \phi(n)$ |
| $q$ | $P$ | productivity of each person, from 0 to 1 |
| $L$ | $B$ | labor that each business gets today (sum of its workers' productivity) |
| $w$ | $B$ | daily wage of each business (one wage for all its workers) |
| $T$ | $A \times A$ for each good | trade today: $T_g[s,b]$ = units of good $g$ from seller $s$ to buyer $b$ |
| $\pi$ | $G \times A$ | posted prices: $\pi[g,s]$ = price of good $g$ at seller $s$ |
| $C$ | $G \times A$ | storage capacity of each good at each agent |
| $S^*$ | $G \times A$ | target stock: the buffer a seller wants to keep (for example 50% of $C$) |
| $U$ | $G \times A$ | unmet demand today: units that buyers wanted but the seller could not sell |
| $\alpha$ | number | how fast prices react to stock and demand (for example 0.1 each day) |
| $\Pi$ | $A \times A$ | payments today: $\Pi[s,b]$ = coins from buyer $b$ to seller $s$ |
| $m$ | families + $P$ | money of each family treasury and each person |
| $O$ | families $\times B$ | ownership: $O[f,b] = 1$ if family $f$ owns business $b$ |
| $H$ | $P \times$ houses | homes: 1 where a person lives |
| $r$ | houses | daily rent of each house |
| $\tau$ | $B$ | daily land tax of each building |
| $D$ | $A \times A$ | one-way travel time in hours from each agent to each other agent |
| $h$ | number | hours in a working day (for example 10) |
| $\kappa$ | $P \times$ crafts | later (section 14): skill of each person in each craft, from 0 to 1 |
| $\rho$ | $P$ | later (section 14): rank of each person: apprentice, journeyman, or master |
| $V$ | $B \times$ ranks | later (section 14): daily wage of each rank at each business |
| $\lambda$ | number | later (section 14): learning rate |
| $\mu$ | number | later (section 14): extra learning when a master works at the same business |

| Operator | Meaning |
|---|---|
| $X^\top$ | transpose: the rows of $X$ become columns |
| $\circ$ | element-wise multiplication of two vectors or matrices of the same shape |
| $\mathrm{diag}(v)$ | a matrix with the vector $v$ on its diagonal and 0 everywhere else |
| $\mathbf{1}$ | a vector of ones: $X \mathbf{1}$ gives row sums, $\mathbf{1}^\top X$ gives column sums |
| $\mathrm{clamp}(v, 0, 1)$ | $v$, limited to the range 0 to 1 |
| $\Delta$ | the change during one day |

## 3. Running example

**Goods** ($G = 6$): grain, flour, bread, logs, timber, furniture.

**Agents:** 4 businesses (Mill, Bakery, Sawmill, Workshop), the external merchant, and 4 people (Ada, Ben, Cy, Di). The merchant has unlimited stock and no recipe (section 7).

**Stock $S$ at the start of the day:**

| | Mill | Bakery | Sawmill | Workshop | Merchant | Ada | Ben | Cy | Di |
|---|---|---|---|---|---|---|---|---|---|
| grain | 6 | | | | ∞ | | | | |
| flour | | 3 | | | | | | | |
| bread | | 4 | | | | 1 | 0 | 2 | 1 |
| logs | | | 2 | | ∞ | | | | |
| timber | | | | 4 | | | | | |
| furniture | | | | 1 | | | | | |

(Empty = 0.)

## 4. Production

### 4.1 Recipe matrix $R$

One cycle of each agent:

| | Mill | Bakery | Sawmill | Workshop | Ada | Ben | Cy | Di |
|---|---|---|---|---|---|---|---|---|
| grain | −1 | | | | | | | |
| flour | +1 | −1 | | | | | | |
| bread | | +4 | | | −1 | −1 | −1 | −1 |
| logs | | | −1 | | | | | |
| timber | | | +2 | −3 | | | | |
| furniture | | | | +1 | | | | |

A person's recipe is "eat one bread". The numbers are illustrative, from [businesses](../../design/businesses/README.md).

### 4.2 Production level $x$

The stock does not multiply $R$. The stock and the labor only **limit** how many cycles run:

$$
x_a = \min\Big(\text{labor limit}_a,\ \min_{g:\,R[g,a]<0} \frac{S[g,a]}{-R[g,a]}\Big)
$$

For a person, the labor limit is 1 (one meal each day).

### 4.3 Update

$$
\Delta S_{\text{production}} = R \cdot \mathrm{diag}(x)
$$

This multiplies each column of $R$ by that agent's level. Quantities are continuous (0.8 bread is permitted).

## 5. People: nourishment, productivity, labor

### 5.1 Nourishment

Each day, with $\text{eaten}_p = x_p$ (0 to 1):

$$
n_p \leftarrow \mathrm{clamp}(n_p - d + k \cdot \text{eaten}_p,\ 0,\ 1)
$$

Start values: decay $d = 0.3$, gain $k = 0.3$. A fed person stays at 1. One day without bread gives 0.7, and two days give 0.4.

### 5.2 Productivity

$$
q_p = \phi(n_p)
$$

Start with $\phi(n) = n$. Other curves to try: $\phi(n) = \sqrt{n}$ (small loss at first, then a fast drop), or a floor such as $\phi(n) = 0.2 + 0.8n$.

People do not stop going to work. They only produce less.

### 5.3 Labor and the labor limit

$$
L = E^\top q \qquad \text{labor limit}_b = c_b \cdot L_b
$$

**Decided:** labor is not a good. The employment matrix $E$ stores who works where, separate from the stock $S$. Reasons: labor cannot be stored; a job is a lasting relationship, not a daily purchase; the fixed daily wage pays for employment, not for each unit of labor; productivity and skill belong to the person; and a business can divide its own workers between production and collecting goods (section 6.6). **Rejected:** labor types as goods (rows of $S$ and $R$), with wages as trades.

**Example.**

| | Mill | Bakery | Sawmill | Workshop |
|---|---|---|---|---|
| Ada | 1 | | | |
| Ben | | 1 | | |
| Cy | | | 1 | |
| Di | | | | 1 |

Nourishment: Ada 1.0, Ben 0.4 (two days without bread), Cy 1.0, Di 1.0, so $q = n$. To keep the example short, the input limits use the stock of section 3, before today's trade.

| | Mill | Bakery | Sawmill | Workshop |
|---|---|---|---|---|
| $L = E^\top q$ | 1.0 | 0.4 | 1.0 | 1.0 |
| $c$ | 4 | 2 | 3 | 0.5 |
| labor limit | 4 | 0.8 | 3 | 0.5 |
| input limit (stock ÷ input for each cycle) | 6 grain ÷ 1 = 6 | 3 flour ÷ 1 = 3 | 2 logs ÷ 1 = 2 | 4 timber ÷ 3 = 1.33 |
| **$x$** | **4** | **0.8** | **2** | **0.5** |
| limited by | labor | labor (hungry baker) | logs | labor |

The bakery makes only $0.8 \times 4 = 3.2$ bread because Ben is hungry. Less bread then makes more people hungry: this is the first feedback loop.

## 6. Money

### 6.1 Who holds money

A family has one treasury ([families](../../design/families/README.md)), so businesses do not hold money. Each business has a **ledger** of its own income and costs, for its profit. The money goes to its owner:

$$
\Delta m_{\text{families}} = O \cdot \Delta\text{ledger}_{\text{businesses}}
$$

People hold their own money.

### 6.2 Wages

$$
\text{person income} = E\, w \qquad \text{business wage cost} = w \circ (E^\top \mathbf{1})
$$

$E w$ gives each person the wage of their employer. $E^\top \mathbf{1}$ counts the workers of each business.

**Decided for the prototype:** a fixed daily wage. A hungry worker gets the full wage and produces less, so the business carries the cost of hunger. Historical alternatives: piece wages (the worker carries the loss) and wages with board (the employer feeds its workers).

**Example:** $w$ = Mill 4, Bakery 4, Sawmill 4, Workshop 6. Then Ada, Ben, and Cy get 4, Di gets 6, and each business pays its wage once (it has one worker).

### 6.3 Trade

For each good $g$:

$$
\Delta S_{\text{trade}}[g,:] = \underbrace{\mathbf{1}^\top T_g}_{\text{in}} - \underbrace{(T_g \mathbf{1})^\top}_{\text{out}}
$$

Payments: the payment matrix $\Pi$ ($A \times A$) is

$$
\Pi[s,b] = \sum_g \pi[g,s]\, T_g[s,b]
$$

The seller gets $\Pi \mathbf{1}$, and the buyer pays $\Pi^\top \mathbf{1}$. There is no delivery fee: the buyer collects the goods with its own workers (section 6.6).

In code, $T$ is a **list of transactions**, not a dense tensor: almost all of its entries are 0.

**Example transactions:**

| good | seller | buyer | units | price | collected by |
|---|---|---|---|---|---|
| grain | Merchant | Mill | 4 | 2 | a Mill worker, at the spawn point |
| logs | Merchant | Sawmill | 3 | 2 | a Sawmill worker, at the spawn point |
| bread | Bakery | Ben | 2 | 1.5 | Ben, on foot |
| furniture | Workshop | Merchant | 1 | 10 | the merchant's own cart |

Bread row of $\Delta S_{\text{trade}}$: Bakery −2, Ben +2. Ben can now eat today.

### 6.4 Rent and land tax

- **Rent** has the same form as wages. $H$ ($P \times$ houses) says where each person lives, and $r$ is the daily rent of each house. Each person pays $H r$, and each house gets $r \circ (H^\top \mathbf{1})$.
- **Land tax** for each building, each day: $\tau_b$ (by building type and footprint, see [businesses](../../design/businesses/README.md)). The money goes to the lord, and leaves the simulation.

### 6.5 Where money enters and leaves

| Enters the city | Leaves the city |
|---|---|
| Exports: the merchant buys surplus at 50% of the reference price | Imports: the merchant sells at 200% of the reference price |
| Start money of families and people | Land tax to the lord |
| (Maybe) savings that newcomers bring | (Maybe) savings that leavers take |

If more money leaves than enters, the city slowly runs out of money. The prototype must show this balance on a chart.

### 6.6 Collection and travel cost

**Decided for the prototype:** the **buyer collects**. A worker of the buying business goes to the seller with a cart and brings the goods back. There is no delivery fee. People already collect their own goods ([population](../../design/population/README.md)), so businesses and people now use the same rule.

**Conflict with the design:** [roads-and-transport](../../design/roads-and-transport/README.md) and [trade](../../design/trade/README.md) say that the seller delivers (Decided), with a delivery fee (Proposed). If the prototype confirms this rule, update them.

**Travel time** $D$:
- **Prototype:** each agent has a position on a simple 2D map. $D[a, a'] = \text{distance}(a, a') / \text{speed}$, with one speed for all trips. The external merchant is at the spawn point at the edge of the map.
- **Game:** pathfinding on roads, tracks, and open ground, with their different speeds.

**Collection labor:** each trip uses the time of a worker of the buyer.

$$
\text{travel hours}_b = \sum_{\text{purchases of } b \text{ today}} 2\, D[s, b] \qquad \text{production labor}_b = L_b - \frac{\text{travel hours}_b}{h}
$$

Production (section 4.2) uses the production labor instead of $L_b$. So a business with far suppliers produces less.

**Travel cost:** to compare sellers, a buyer adds the wage of the trip to the price. For one cart load:

$$
\text{cost for each unit}[s, b] = \pi[g, s] + \frac{2\, D[s, b] \cdot w_b / h}{\text{units}}
$$

$2D$ is the round trip, and $w_b / h$ is the buyer's own wage for each hour. The buyer does not pay this money to anyone: it is the value of its worker's time. The price that the buyer sees still grows with distance.

**Special cases:**
- **People** walk, with the same rule: $\pi[g, s] + 2\, D[p, s] \cdot w / h$, where $w$ is the person's own wage.
- **Imports:** the buyer collects at the spawn point. This is a long trip, so imports cost much labor.
- **Exports:** the merchant collects from the seller with its own carts. They use no local labor.
- **Long trips:** if $D[s, b] > h$, the goods arrive the next day.
- **Hunger does not slow carriers.** Productivity affects production only.

## 7. The external merchant

- Unlimited stock and unlimited demand.
- Sells at $2 \times$ reference price. The buyer collects at the spawn point (section 6.6).
- Buys at $0.5 \times$ reference price. The merchant collects with its own carts.
- It is a price floor and a price ceiling for the local economy ([trade](../../design/trade/README.md)).

## 8. Decision rules (the part to iterate on)

Start with the rules from the design docs. Each rule is one function, so we can swap it.

| Decision | Who | When | First rule (from the docs) |
|---|---|---|---|
| Sales price | business | daily | continuous rule of section 8.1: the price follows stock and unmet demand |
| Order an input | business | daily | when stock < 50% of storage, order one cart load (10 units) |
| Choose a supplier | business | every 5 days | lowest effective cost = (price + travel cost, section 6.6) × (1 − preference); switch only if ≥ 5% better |
| Buy bread | person | daily | when bread < 1, buy 2 from the seller with the lowest price + walking time |
| Buy furniture | person | daily | when savings > price |
| Wage | business | daily | up when jobs stay open, down when many people apply |
| Choose a job | person | every 5 days | best wage − commute cost; change only if ≥ 10% better |
| Choose a home | person | every 5 days | best rent + walking time to work; same threshold |
| Rent | house | every 28 days | section 8.3 |
| Build a house or a business | family (AI) | every 7 days | section 8.2 |

**Note:** the prototype changed several of these rules in rounds 1–3 (hiring and wages by worker value, outside wage, closing by family value). The prototype report lists them. This table is not updated yet.

### 8.1 Sales price

Each seller has a posted price for each good. Once each day, the price moves with the seller's stock and the demand that it could not meet:

$$
\pi[g,s] \leftarrow \pi[g,s] \cdot \exp\!\Big(\alpha \cdot \frac{U[g,s] - (S[g,s] - S^*[g,s])}{C[g,s]}\Big)
$$

- **Stock above the target:** the price goes down. **Stock below the target:** the price goes up.
- **Unmet demand** $U$ makes the price go up faster. Without it, a seller with 0 stock raises its price at the same speed for a small shortage and for a large one.
- **Stable point:** the price stops moving when the seller sells as fast as it produces, its stock stays at the target, and no buyer leaves with nothing.
- **Multiplicative:** a cheap good and an expensive good change by the same percentage.
- **No cost tracking** is necessary. An average unit cost can still be computed, but only to show profit.

**Example** with $C = 20$, $S^* = 10$, $\alpha = 0.1$, and no unmet demand:

| stock | 20 (full) | 15 | 10 (target) | 5 | 0 (sold out) |
|---|---|---|---|---|---|
| price change each day (about) | −5% | −2.5% | 0% | +2.5% | +5% |

With 0 stock and 20 units of unmet demand: $\exp(0.1 \times 30/20) = \exp(0.15)$, so about +16% each day.

**Limits:**
- **Floor:** the player can set a minimum price (proposed in [trade](../../design/trade/README.md)).
- **No ceiling rule:** the external merchant sells at 2 × the reference price. When a local price is higher, buyers go to the merchant, local sales stop, stock grows, and the price falls again.

**Historical basis:** a craftsman set a price, saw whether the goods sold, and changed it. Towns also regulated staples: in England, the Assize of Bread and Ale fixed the price of a loaf and changed its weight with the grain price. A regulated bread price is an idea for later, with politics.

**Note:** the trade design ([trade](../../design/trade/README.md)) still says cost-plus (unit cost + margin). This rule replaces it in the prototype. If the prototype confirms it, update the trade design.

### 8.2 Investor (AI families)

**Rule in rounds 1–3 (replaced).** Every 7 days, each family whose treasury is above the building cost plus a reserve (100):
1. **House:** builds one when the population has reached the number of homes − 1 (homes under construction included), or when a newcomer found no home last week. It does not look at rents.
2. **Business:** only when no job is open in town. For each business type that is not already under construction, it computes the margin of one worker:

$$
\text{margin} = \frac{c \cdot (\text{output value} - \text{input cost}) - \text{average wage}}{\text{average wage}}
$$

   A type is a candidate if its sellers sold out last week (or nobody sells it), using the average local price; or if exporting its output pays, using the merchant's buy price. The family builds the candidate with the highest margin, if the margin is at least 30%.

**Problems with that rule:**
- Houses are built blindly, when people arrive, even when rents are too low to pay for the house.
- The business margin ignores the building cost and how much the town can buy, so families overbuild and later close businesses.

**Rule since round 4: return on investment.** A family invests when it expects to get its money back fast enough, based on today's prices. Every 7 days, each family with money above its reserve compares all candidates (a house, and each business type that is not already under construction):

$$
\text{payback days} = \frac{\text{building money} + \text{building timber} \times \text{timber price}}{\text{expected daily profit}}
$$

It builds the candidate with the shortest payback, if that payback is shorter than a limit (for example 120 days). If no candidate pays back in time, it builds nothing and keeps the money.

**Expected daily profit of a house:**

$$
\text{rent} \times \text{expected tenants} - \text{house land tax}
$$

Rent is today's average rent. A new house only gets the people who cannot find a home today: expected tenants = newcomers who found no home last week − free places in town, between 0 and the capacity. (A first version used the average occupancy of the town; it built 45 houses for 114 people, because a house looks very profitable when you assume that it fills up.)

**Expected daily profit of a business:**

$$
\text{workers} \times (\text{worker value} - \text{average wage}) - \text{land tax}
$$

- **Worker value** at the price that the new business expects: the average local price for a local good, the merchant's buy price for an export.
- **Workers:** as many as the business can sell for, up to its jobs. For an export that pays, there is no limit. For a local good, the new business only gets the demand that nobody meets today, minus what the open jobs at existing businesses of the same type could still add:

$$
\text{workers} = \mathrm{clamp}\Big(\frac{\text{unmet demand and imports per day} - \text{open capacity}}{c \times \text{output units per cycle}},\ 0,\ \text{jobs}\Big)
$$

- **When jobs are open in town** (a labor shortage), only local shortages count, not exports.

**What this changes:**
- Families build houses only when rents pay. While rents are low, nobody builds houses, the town fills up, newcomers find no home, and rents rise (with a rent rule that follows occupancy). Then houses pay again. This needs the rent fix (rents follow occupancy, not only blocked newcomers).
- A new business is sized to the real shortage, so fewer businesses are built and then closed.
- The payback limit is a personality: a patient family accepts a long payback, a cautious one only a short one.

**Known problem (round 4):** the rule does not see the labor limit of the whole town. Families create more jobs than the town has people (about 110 jobs for 85 people in the market town), so new bakeries stay understaffed and bread runs short.

### 8.3 Rent (sticky)

Rents change slowly, as the families that own the houses see occupancy over several weeks.
- Each house reviews its rent once every 28 days, with the occupancy of the last 28 days ($\text{now}$) and of the 28 days before ($\text{before}$).
- **Up 5%** if the house was full for the whole period ($\text{now} \ge 0.95$).
- **Down 5%** only when occupancy falls ($\text{now} < \text{before} - 0.02$) or is below half. Never below the floor (0.1).
- Otherwise the rent stays.
- A new house starts at the average rent of the town.
- **People move slowly too:** each person compares homes once every 28 days, and moves only if rent + commute is at least 10% cheaper elsewhere.

## 9. One day (step order)

1. **Decisions** (section 8): prices, wages, orders, suppliers, jobs, homes.
2. **Trade:** fill orders and purchases. Apply $\Delta S_{\text{trade}}$ and the payments. Each collection uses labor of the buyer (section 6.6).
3. **Productivity:** $q = \phi(n)$ from yesterday's nourishment.
4. **Production:** compute $x$ with the labor that is left after collections, then $S \mathrel{+}= R \cdot \mathrm{diag}(x)$. People eat here.
5. **Nourishment:** update $n$ from what each person ate.
6. **Money:** wages, rent, land tax.
7. **End of day:** people who were hungry or without a job for too long leave; new people arrive when homes and jobs are free.

## 10. Checks (tests)

- **Goods:** each change of $S$ comes from $R \cdot \mathrm{diag}(x)$, trade, or the merchant. The sum over agents of each good changes only through production and the merchant.
- **Money:** the total money changes only through the merchant, the lord, start money, and arrivals and departures.
- **Limits:** no stock and no person's money below 0. A family treasury can go below 0 ([families](../../design/families/README.md)).

## 11. The game is continuous; this model is an approximation

The daily steps exist only in the Python prototype. The game simulates production, trade, and eating as processes in continuous time. We use the daily model to find rules and numbers that are fun, and then tune the continuous game so that its daily totals match the daily model.

**Production in the game:**
1. A cycle starts when the inputs and a worker are available. The inputs leave the stock at the start of the cycle.
2. During the cycle, the work is a work-in-progress state of the business. The player does not see it.
3. After the cycle time (some hours, longer when the workers are less productive), the outputs go into the output stock.

In the daily model, $x_a$ is the number of cycles in one day. In the game, the cycle time is the length of the working day divided by that number.

**Trade in the game:** a worker of the buyer goes with a cart to the seller, pays and loads the goods there, and brings them back. The goods arrive after the round trip.

**People in the game:** nourishment goes down continuously, and a person eats at meal times.

**Money in the game:** wages, rent, and land tax are paid at fixed times (for example each day or each month).

**Where the two models differ:**
- **Delays.** In the game, inputs leave the stock at the start of a cycle, and goods spend time in work in progress and in transit. The daily model ignores these delays, so the game has more goods "on the way" and less in stock. If this matters, the prototype can add a delay of a fraction of a day for each trade.
- **Order inside a day.** The daily model applies its steps in a fixed order (section 9). In the game, they happen at the same time.

**Calibration test:** run the same scenario in both models and compare daily totals: goods made, goods eaten, money of each family, and prices. The totals must agree within a tolerance.

## 12. Python prototype plan

- **Location:** `prototypes/econ-sim/` (Python, numpy, matplotlib).
- **Structure:**
  - `state.py`: the matrices of section 2.
  - `step.py`: one day (section 9).
  - `rules.py`: the decision rules (section 8), each a replaceable function.
  - `scenarios.py`: start states.
  - `run.py`: runs N days and draws charts.
- **Charts:** prices of each good at each seller; stock; money of each family and the total money in the city; nourishment and productivity; employment; production of each business.
- **First experiments:**
  1. **Baseline:** one business of each type, 4–10 people. Does it reach a stable state?
  2. **Two bakeries:** two families compete in bread. Is there a price war? Who wins, and why?
  3. **Supply shock:** the merchant has no grain for 5 days. How does hunger spread through the city?
  4. **Hunger curve:** compare $\phi(n)$ curves. Does hunger make a crisis spiral, or does the city recover?
  5. **Money balance:** do the exports pay for the imports and the land tax?

## 13. Open questions

- **Steps:** one step each day, or several?
- **People:** individual adults (this draft) or households ([population](../../design/population/README.md), open question).
- **Continuous goods:** keep fractions (this draft), or whole units?
- **Start values:** start money, land tax rates, reference prices.
- **Price rule values:** the reaction rate $\alpha$ and the target stock $S^*$. Too large an $\alpha$ makes prices swing up and down.
- **Travel values:** the travel speed and the map size of the prototype.

## 14. Later extension: ranks and skills

**Status:** not in V0, and not in the first Python prototype. V0 and the prototype use one wage for each business (section 6.2). If we add this extension, we add all of it: ranks and skills for each person. A simple skill premium on one wage is rejected.

**Design:** [guilds](../../design/guilds/README.md) (workers gain skills by practice; apprentices learn faster with a master at the same business).

### 14.1 State of each person

- **Skill** $\kappa[p, \text{craft}]$ from 0 to 1, one value for each craft (milling, baking, sawing, carpentry).
- **Rank** $\rho_p$: apprentice, journeyman, or master, in the craft of the person's job.
- Each business has one craft: $\text{craft}(b)$. A bakery is baking.

### 14.2 Learning

Each day that person $p$ works at business $b$:

$$
\kappa[p, \text{craft}(b)] \leftarrow \kappa + \lambda\,(1 - \kappa)\,(1 + \mu \cdot \text{master at } b)
$$

- Learning is fast at first and slow near 1.
- "master at $b$" is 1 when a master works at the same business, else 0.
- **Promotion** (first proposal): apprentice → journeyman at $\kappa \ge 0.5$, journeyman → master at $\kappa \ge 0.9$. Later, a guild can approve the promotion to master.

### 14.3 Labor

Skill multiplies productivity:

$$
L_b = \sum_p E[p,b]\; q_p\; \kappa[p, \text{craft}(b)]
$$

Two ways to use the ranks in production (open):
- **Fixed mix:** a business produces only if it has at least one journeyman or master. Historically, a workshop needed a master.
- **Free mix:** only $L_b$ counts. Many apprentices can replace one master.

### 14.4 Wages

$V[b, \rho]$ is the daily wage of rank $\rho$ at business $b$.

$$
\text{person income}_p = \sum_b E[p,b]\; V[b, \rho_p] \qquad \text{business wage cost}_b = \sum_p E[p,b]\; V[b, \rho_p]
$$

- **Apprentices:** a low wage, historically board and lodging instead of money.
- **Journeymen:** a day wage. Later, guilds can set a guild rate ([guilds](../../design/guilds/README.md)).
- **Masters:** the highest wage. In the game, families own the businesses, so a master is a senior employee, not the owner.

### 14.5 What it adds to the game

- **Training:** a family pays apprentices while they learn. The investment pays later.
- **Poaching:** a rival with a better journeyman wage can hire away the people that you trained, because people choose their own jobs.
- **Team mix:** a few expensive masters, or many cheap apprentices.
- **Guilds:** guild relations decide how easily a family hires skilled people.

### 14.6 Open questions

- Fixed mix or free mix (section 14.3)?
- Does skill decay when a person does not practice a craft?
- Can a person hold skill in several crafts, and change craft?
- Do apprentices get board (food from the employer) instead of money?
- Promotion: automatic thresholds, or a guild decision?
