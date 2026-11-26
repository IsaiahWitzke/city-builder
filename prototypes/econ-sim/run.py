"""Run the scenarios, save the result as a round or a draft, and rebuild report/report.html with every saved round.

Usage:
  .venv/bin/python run.py                                   # draft, all scenarios
  .venv/bin/python run.py baseline growth                   # draft, some scenarios
  .venv/bin/python run.py --round "5 wage competition"      # save as a new round (uses notes.json)
  .venv/bin/python run.py --set arrival_wage_gain=0 ...     # change parameters for this run
"""

import argparse
import json
import re
import shutil
from dataclasses import asdict, fields, replace
from multiprocessing import Pool
from pathlib import Path

import numpy as np

from params import Params
from report import metrics, plot, plot_map, write_report
from scenarios import SCENARIOS
from step import day

ROOT = Path(__file__).parent
REPORT = ROOT / "report"
SEEDS = 5


def check_money(w, before: float):
    f = w.flows
    expected = (
        before + f["exports"] + f["arrivals"] - f["imports"] - f["land tax"] - f["construction"] - f["demolition"] - f["departures"]
    )
    actual = w.total_money()
    assert abs(expected - actual) < 1e-6 * max(1.0, abs(actual)), f"money not conserved: expected {expected:.4f}, actual {actual:.4f}"


def simulate(name: str, params: Params):
    w = SCENARIOS[name][1](params)
    before = w.total_money()
    for _ in range(w.p.days):
        day(w)
    check_money(w, before)
    return w


def seed_summary(job):
    name, params, seed = job
    w = simulate(name, replace(params, seed=seed))
    closed = sum(v for k, v in w.flows.items() if k.startswith("closed"))
    return w.history["population"][-1], max(w.history["population"]), w.flows["left hungry"], closed


def parse_overrides(pairs: list[str]) -> dict:
    defaults = {f.name: getattr(Params(), f.name) for f in fields(Params)}
    out = {}
    for pair in pairs:
        key, value = pair.split("=", 1)
        kind = type(defaults[key])
        out[key] = value.lower() in ("1", "true", "yes") if kind is bool else kind(value)
    return out


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("scenarios", nargs="*")
    parser.add_argument("--round", dest="round_name")
    parser.add_argument("--set", dest="overrides", action="append", default=[])
    args = parser.parse_args()

    overrides = parse_overrides(args.overrides)
    params = replace(Params(), **overrides)
    names = args.scenarios or list(SCENARIOS)

    rounds = REPORT / "rounds"
    rounds.mkdir(parents=True, exist_ok=True)
    if args.round_name:
        number = len([d for d in rounds.iterdir() if d.is_dir()]) + 1
        slug = re.sub(r"[^a-z0-9]+", "-", re.sub(r"^\d+\s*", "", args.round_name).lower()).strip("-")
        target = rounds / f"{number:02d}-{slug}"
        title = f"Round {args.round_name}"
    else:
        target = REPORT / "draft"
        title = "Draft (not saved as a round)"
    if target.exists():
        shutil.rmtree(target)
    target.mkdir(parents=True)

    notes = json.loads((ROOT / "notes.json").read_text()) if (ROOT / "notes.json").exists() else {}
    jobs = [(name, params, seed) for name in names for seed in range(1, SEEDS + 1)]
    with Pool() as pool:
        summaries = dict(zip([(n, s) for n, _, s in jobs], pool.map(seed_summary, jobs)))

    scenarios = []
    for name in names:
        description = SCENARIOS[name][0]
        w = simulate(name, params)
        plot(w, target / f"{name}.png", f"{name}: {description}")
        plot_map(w, target / f"{name}-map.png", f"{name}: buildings at day {w.p.days}")
        runs = np.array([summaries[(name, s)] for s in range(1, SEEDS + 1)], float)
        seeds = [
            ("Population at the end", f"mean {runs[:, 0].mean():.0f} (min {runs[:, 0].min():.0f}, max {runs[:, 0].max():.0f})"),
            ("Highest population", f"mean {runs[:, 1].mean():.0f}"),
            ("People who left hungry", f"mean {runs[:, 2].mean():.0f} (min {runs[:, 2].min():.0f}, max {runs[:, 2].max():.0f})"),
            ("Businesses closed", f"mean {runs[:, 3].mean():.1f}"),
        ]
        scenarios.append(
            {"name": name, "description": description, "days": w.p.days, "notes": notes.get(name, ""), "metrics": metrics(w), "seeds": seeds, "images": True}
        )
        print(f"{name}: population {w.history['population'][-1]}, mean over {SEEDS} seeds {runs[:, 0].mean():.0f}, left hungry {runs[:, 2].mean():.0f}")

    meta = {
        "title": title,
        "intro": notes.get("_intro", "") if args.round_name else "",
        "overrides": {k: str(v) for k, v in overrides.items()},
        "params": {k: str(v) for k, v in asdict(params).items()},
        "seeds": SEEDS,
        "scenarios": scenarios,
    }
    (target / "meta.json").write_text(json.dumps(meta, indent=1, ensure_ascii=False))
    write_report(REPORT)
    print(REPORT / "report.html")


if __name__ == "__main__":
    main()
