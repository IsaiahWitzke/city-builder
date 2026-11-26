from dataclasses import replace

from params import BREAD, FLOUR, FURNITURE, GRAIN, LOGS, TIMBER, Params
from rules import choose_jobs, free_homes, move_in
from world import World


def village(p: Params, second_bakery: bool = False, people: int = 7) -> World:
    """Two families: A owns the grain chain, B the wood chain. Each owns one house."""
    w = World(p)
    a = w.add_family("A (bread)", 200.0)
    b = w.add_family("B (wood)", 200.0)
    mill = w.add_business("mill", a, (-0.2, 0.3))
    bakery = w.add_business("bakery", a, (0.15, 0.2))
    sawmill = w.add_business("sawmill", b, (-0.3, -0.3))
    workshop = w.add_business("workshop", b, (0.25, -0.25))
    w.add_house(a, (0.0, 0.45))
    w.add_house(b, (0.0, -0.45))
    w.S[GRAIN, mill], w.S[FLOUR, mill] = 15, 5
    w.S[FLOUR, bakery], w.S[BREAD, bakery] = 10, 15
    w.S[LOGS, sawmill], w.S[TIMBER, sawmill] = 15, 10
    w.S[TIMBER, workshop], w.S[FURNITURE, workshop] = 10, 1
    if second_bakery:
        c = w.add_family("C (bread rival)", 200.0)
        rival = w.add_business("bakery", c, (0.45, 0.05))
        w.S[FLOUR, rival], w.S[BREAD, rival] = 10, 10
        w.add_house(c, (0.5, 0.35))
    for _ in range(people):
        person = w.add_person(15.0)
        move_in(w, person, free_homes(w)[0])
        w.S[BREAD, person] = 2
    choose_jobs(w)
    return w


def stock_up(w: World, b: int):
    kind = w.btype[b]
    start = {"mill": {GRAIN: 15, FLOUR: 5}, "bakery": {FLOUR: 10, BREAD: 15}, "sawmill": {LOGS: 15, TIMBER: 10}, "workshop": {TIMBER: 10, FURNITURE: 1}}
    for g, units in start[kind].items():
        w.S[g, b] = units


def market_town(p: Params, people: int = 16) -> World:
    """Four families, two businesses of each type, owners mixed so that every chain crosses families."""
    w = World(p)
    a = w.add_family("A (mill, bakery)", 200.0)
    b = w.add_family("B (sawmill, workshop)", 200.0)
    c = w.add_family("C (mill, sawmill)", 200.0)
    d = w.add_family("D (bakery, workshop)", 200.0)
    layout = [
        ("mill", a, (-0.4, 0.4)), ("bakery", a, (0.1, 0.5)),
        ("sawmill", b, (-0.5, -0.4)), ("workshop", b, (0.2, -0.5)),
        ("mill", c, (0.5, 0.3)), ("sawmill", c, (-0.1, -0.6)),
        ("bakery", d, (-0.2, 0.2)), ("workshop", d, (0.5, -0.2)),
    ]
    for kind, owner, pos in layout:
        stock_up(w, w.add_business(kind, owner, pos))
    for owner, pos in [(a, (-0.1, 0.7)), (b, (-0.2, -0.85)), (c, (0.75, 0.1)), (d, (-0.6, 0.0)), (a, (0.35, 0.75))]:
        w.add_house(owner, pos)
    for _ in range(people):
        person = w.add_person(15.0)
        move_in(w, person, free_homes(w)[0])
        w.S[BREAD, person] = 2
    choose_jobs(w)
    return w


SCENARIOS = {
    "baseline": (
        "One business of each type, two families, 10 jobs and 10 homes. No new buildings.",
        lambda p: village(p),
    ),
    "two-bakeries": (
        "A third family opens a rival bakery next to family A's bakery. 13 jobs, 15 homes.",
        lambda p: village(p, second_bakery=True, people=9),
    ),
    "grain-shock": (
        "Baseline, but the merchant has no grain from day 80 to day 95.",
        lambda p: village(replace(p, grain_shock=(80, 95))),
    ),
    "growth": (
        "Baseline with the investor: every 7 days, each family builds the house or business with the shortest payback (building cost ÷ expected daily profit at today's prices), if it pays back within 120 days.",
        lambda p: village(replace(p, growth=True, days=max(p.days, 360))),
    ),
    "market-town": (
        "Four families, two businesses of each type with mixed owners (A: mill + bakery, B: sawmill + workshop, C: mill + sawmill, D: bakery + workshop). 20 jobs, 25 homes, 16 people at the start. No new buildings.",
        lambda p: market_town(p),
    ),
    "market-town-shock": (
        "Market town, but the merchant has no grain from day 80 to day 95.",
        lambda p: market_town(replace(p, grain_shock=(80, 95))),
    ),
    "market-town-growth": (
        "Market town with the investor rule for all four families.",
        lambda p: market_town(replace(p, growth=True, days=max(p.days, 360))),
    ),
}
