# Economy simulation prototype

A daily-step model of the V0 economy, for finding rules and numbers that are fun. The math is in [docs/tech/simulation-core/economy-math.md](../../docs/tech/simulation-core/economy-math.md).

## Run

```sh
/opt/homebrew/bin/python3.13 -m venv .venv
.venv/bin/pip install numpy matplotlib
.venv/bin/python run.py                                 # draft: all scenarios, 5 seeds each
.venv/bin/python run.py baseline growth                 # draft: some scenarios
.venv/bin/python run.py --set arrival_wage_gain=0       # draft with a parameter changed
.venv/bin/python run.py --round "6 my change"           # save as a new round (observations from notes.json)
open report/report.html
```

The report keeps every saved round (`report/rounds/`), oldest first, and shows the draft (`report/draft/`, not in git) at the end.

## Files

- `params.py`: goods, business types, and every value to tune.
- `world.py`: the state (stock, capacity, prices, unmet demand, people, houses, families).
- `rules.py`: the decision rules (prices, hiring, wages, rents, jobs, homes, arrivals, departures, investor).
- `step.py`: one day, in the order of economy-math section 9.
- `scenarios.py`: start states.
- `report.py`, `run.py`: charts, the money check, the seed summary, and `report/report.html`.
- `notes.json`: the observations for the next saved round.
