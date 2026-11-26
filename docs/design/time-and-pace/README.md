# Time and Pace

**Status:** Decided for real time, the calm pace, the activity-based time scale, movement speed, the short night, pause, and game speed. The calendar and the day structure are Proposed.
**Parent:** [Game Design](../README.md).
**Source:** [design-exploration.md](../design-exploration.md), sections 14 (Time and Simulation) and 16.1.
**Technology:** [simulation-core](../../tech/simulation-core/README.md), [client-server](../../tech/client-server/README.md).

## Purpose

Define how time passes in the game, how fast the city changes, and how players pause and change speed.

## Decisions

### Real time

- **Real time, in the style of Anno.** The city, businesses, people, and carts operate continuously. There are no turns.
- **Day length:** one in-game day lasts about 5 real minutes at the slowest speed.
- **Compressed calendar:** a month is a small number of in-game days, so monthly costs (land tax, road maintenance) occur often enough.
- **No offline progression:** the simulation runs only while the server runs. The server runs only while a player hosts it or clients are connected to it.

### A calm pace

- The game is real time, but it must feel calm.
- Pausing is a normal way to play. Players pause to talk with their friends, plan their strategy, and make changes.
- **All player actions work while the game is paused:** placing buildings, drawing roads, setting prices, wages, and trade preferences, making offers, and opening all panels. The changes take effect when the game continues.

### The time scale depends on the activity

A day is not a real day that is played faster. Each kind of activity has its own time scale:
- **Movement looks natural.** At the slowest game speed, people walk and carts move at a speed that looks natural to the player. In world units, movement is faster than in reality: people walk at about 3–4 m/s, and the walk motion is faster to match. In a 5-minute day, a person can walk about 1 km.
- **Work is very fast.** Production, construction, and other routine work inside buildings is strongly compressed. For example, a furniture workshop makes furniture, and builders finish a house, much faster than in reality (at least 20 times faster).
- **Consequence:** walking and transport take a much larger part of the day than in reality.
- **People walk mainly for visual effect.** The walks of people show the life of the city, and a long commute makes a worker less satisfied with the job (see [population](../population/README.md)). A commute does not change production.
- **Transport of goods is the real gameplay effect of distance.** A seller delivers with its own workers, and a worker can do only a limited number of trips in a day. Long deliveries take workers away from production, and the buyer pays a higher delivery fee (see [roads-and-transport](../roads-and-transport/README.md)).
- Example: a building takes a few in-game days to construct, not a year.

### Night is almost instant

- At the end of the day, everybody goes home.
- Night lasts only a few seconds. Then people come out of their homes again.
- There is no long dark period.

### Pause and game speed

The rules are the same as in Paradox games (for example, Europa Universalis IV):
- **Speeds:** pause, slow, medium, and fast.
- **One shared speed.** All players play at the same speed.
- **Any player can change the speed** to any value, for all players. The change occurs immediately.
- **Any player can pause and unpause.** The change occurs immediately, with no countdown.
- **Singleplayer:** the player controls the speed.

## Proposals

### Calendar

**Proposed.**
- 1 month = 5 in-game days (25 real minutes at the slowest speed).
- 1 season = 3 months (15 days).
- 1 year = 4 seasons (60 days).
- The date shows the day of the season, for example "Day 12, Spring, Year 3".
- Monthly events occur on the first day of each month: land tax, road maintenance, and the end of the financial month.
- The automatic supplier review (every 5 days, see [trade](../trade/README.md)) then occurs once a month.

**Reasons:** a land tax every 25 real minutes is frequent enough to matter. A year is long enough for a long game session to show seasons.

**Alternatives:** 3-day months (more frequent costs, short supplier review interval), 7-day months (closer to reality, but costs feel rare).

### Day structure

**Proposed.**
- One clock for the whole city.
- **A work bell** sets the start and the end of the working day for all businesses.
- **Morning:** each person leaves home early enough to arrive at work before the start bell. People who live far away leave first, so the player sees the city wake up in waves. Some people stop at the bakery.
- **Work time:** from the start bell to the end bell, workers produce at the compressed work rate, or deliver goods (see [roads-and-transport](../roads-and-transport/README.md)).
- **Evening:** people walk home, possibly via the bakery.
- **Night:** a few seconds, with a short dusk and dawn.

**Decided within this structure:** every worker produces the same amount during the working day, wherever the worker lives. A long commute only makes the worker less satisfied with the job (see [population](../population/README.md)).

**Historical basis:** most artisans lived and worked in the same building, and apprentices often lived in the master's household. Town work bells, for example the *Werkglocke* of the Flemish cloth towns in the 14th century, set the working day for everyone. A worker who lived far away left home earlier.

**Reasons:** one clock is necessary for multiplayer and for monthly costs. The bell gives the city a visible daily rhythm.

**Alternatives:** each person works until a fixed amount of work is done, with no shared clock (rejected: people and businesses then have different days, and monthly costs become unclear).

### Speeds

**Proposed.**
- Slow is the reference speed: walking looks natural, and a day lasts about 5 real minutes.
- Medium is 2× slow. Fast is 3× slow.
- The HUD shows a notification when another player pauses, unpauses, or changes the speed (see [ui](../ui/README.md)).

## Open questions

- How long are the morning and evening phases? They must be long enough for normal commutes in a town of about 500 m across ([initial-map](../initial-map/README.md)).
- **Work compression.** If the working day is about 2–3 real minutes, an 8-hour working day is compressed about 200 times, which is much more than 20 times. Is that acceptable, or does the working day need to be longer?
- Do seasons change gameplay? This becomes important with farms in V1 (see [economy](../economy/README.md)).
