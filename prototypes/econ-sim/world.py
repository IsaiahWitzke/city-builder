from collections import defaultdict, deque
from dataclasses import dataclass, field

import numpy as np

from params import BREAD, BUSINESS_TYPES, GOODS, GRAIN, Params

FREE, BUSINESS, PERSON, MERCHANT = range(4)
MAX_AGENTS = 800


@dataclass
class House:
    owner: int
    pos: np.ndarray
    capacity: int
    rent: float
    tenants: set = field(default_factory=set)
    occupancy: deque = field(default_factory=lambda: deque(maxlen=56))


@dataclass
class Site:
    owner: int
    kind: str
    pos: np.ndarray
    days_left: int


class World:
    """All state. Rows of S, C, price, and U are goods; columns are agents (businesses, people, the merchant)."""
    
    def __init__(self, p: Params):
        self.p = p
        self.rng = np.random.default_rng(p.seed)
        self.day = 0
        g, n = len(GOODS), MAX_AGENTS

        self.kind = np.zeros(n, int)
        self.btype = np.full(n, "", dtype=object)
        self.owner = np.full(n, -1)
        self.pos = np.zeros((n, 2))

        self.S = np.zeros((g, n))
        self.C = np.zeros((g, n))
        self.price = np.zeros((g, n))
        self.U = np.zeros((g, n))

        self.wage = np.zeros(n)
        self.staff_target = np.zeros(n, int)
        self.last_U = np.zeros((g, n))
        self.employer = np.full(n, -1)
        self.home = np.full(n, -1)
        self.money = np.zeros(n)
        self.nourishment = np.ones(n)
        self.hungry_days = np.zeros(n, int)
        self.jobless_days = np.zeros(n, int)
        self.low_wage_days = np.zeros(n, int)
        self.travel_hours = np.zeros(n)
        self.produced = np.zeros((g, n))

        self.supplier: dict[tuple[int, int], int] = {}
        self.profit = defaultdict(lambda: deque(maxlen=7 * p.close_after_loss_weeks))
        self.value_history = defaultdict(lambda: deque(maxlen=p.value_average_days))
        self.utilization = defaultdict(lambda: deque(maxlen=p.staff_review_days))
        self.family_value = defaultdict(lambda: deque(maxlen=7 * p.close_after_loss_weeks))
        self.today_saving = np.zeros(n)
        self.today_profit = np.zeros(n)
        self.created = np.zeros(n, int)
        self.last_export = np.full((g, n), -999)
        self.unmet_week = deque(maxlen=7)
        self.imported_today = np.zeros(g)

        self.houses: list[House] = []
        self.families: list[dict] = []
        self.sites: list[Site] = []
        self.blocked_by_homes = 0
        self.blocked_by_homes_week = deque(maxlen=7)

        self.flows = defaultdict(float)
        self.history = defaultdict(list)

        self.merchant = self.add_agent(MERCHANT, np.array([-1.5, 0.0]))

    def add_agent(self, kind: int, pos: np.ndarray) -> int:
        a = int(np.flatnonzero(self.kind == FREE)[0])
        self.kind[a] = kind
        self.pos[a] = pos
        self.S[:, a] = 0
        self.C[:, a] = 0
        self.price[:, a] = 0
        self.U[:, a] = 0
        self.employer[a] = -1
        self.home[a] = -1
        self.money[a] = 0
        self.nourishment[a] = 1
        self.hungry_days[a] = 0
        self.jobless_days[a] = 0
        self.low_wage_days[a] = 0
        self.profit.pop(a, None)
        self.value_history.pop(a, None)
        self.utilization.pop(a, None)
        self.family_value.pop(a, None)
        self.last_export[:, a] = -999
        self.created[a] = self.day
        return a

    def add_family(self, name: str, treasury: float) -> int:
        self.families.append({"name": name, "treasury": treasury})
        return len(self.families) - 1

    def add_business(self, kind: str, owner: int, pos, price=None, wage=None) -> int:
        t = BUSINESS_TYPES[kind]
        a = self.add_agent(BUSINESS, np.asarray(pos, float))
        self.btype[a] = kind
        self.owner[a] = owner
        self.wage[a] = wage if wage is not None else self.p.start_wage
        self.staff_target[a] = t.jobs
        for g in list(t.inputs) + list(t.outputs):
            self.C[g, a] = self.p.capacity[g]
        for g in t.outputs:
            self.price[g, a] = price if price is not None else self.p.reference_price[g]
        return a

    def add_house(self, owner: int, pos) -> int:
        rent = float(np.mean([h.rent for h in self.houses])) if self.houses else self.p.start_rent
        self.houses.append(House(owner, np.asarray(pos, float), self.p.house_capacity, rent))
        return len(self.houses) - 1

    def add_person(self, money: float) -> int:
        a = self.add_agent(PERSON, np.zeros(2))
        self.money[a] = money
        self.C[BREAD, a] = self.p.bread_capacity
        return a

    def remove_person(self, a: int):
        h = self.home[a]
        if h >= 0:
            self.houses[h].tenants.discard(a)
        self.kind[a] = FREE
        self.employer[a] = -1
        self.home[a] = -1

    def people(self) -> np.ndarray:
        return np.flatnonzero(self.kind == PERSON)

    def businesses(self, kind: str | None = None) -> np.ndarray:
        idx = np.flatnonzero(self.kind == BUSINESS)
        return idx if kind is None else idx[self.btype[idx] == kind]

    def sellers(self, good: int) -> list[int]:
        return [int(b) for b in self.businesses() if good in BUSINESS_TYPES[self.btype[b]].outputs]

    def employees(self, b: int) -> np.ndarray:
        return np.flatnonzero((self.employer == b) & (self.kind == PERSON))

    def vacancies(self, b: int) -> int:
        return self.staff_target[b] - len(self.employees(b))

    def travel(self, a: int, b: int) -> float:
        return float(np.linalg.norm(self.pos[a] - self.pos[b])) / self.p.speed_km_h

    def merchant_price(self, good: int) -> float:
        return self.p.reference_price[good] * self.p.merchant_sell

    def merchant_buy_price(self, good: int) -> float:
        return self.p.reference_price[good] * self.p.merchant_buy

    def merchant_has(self, good: int) -> bool:
        shock = self.p.grain_shock
        return not (good == GRAIN and shock and shock[0] <= self.day < shock[1])

    def pay_family(self, family: int, amount: float):
        self.families[family]["treasury"] += amount

    def total_money(self) -> float:
        return sum(f["treasury"] for f in self.families) + float(self.money[self.people()].sum())
