import numpy as np

from params import BUSINESS_TYPES, TIMBER
from world import Site, World


def productivity(w: World, n: np.ndarray) -> np.ndarray:
    curve = w.p.productivity_curve
    if curve == "sqrt":
        return np.sqrt(n)
    if curve == "floor":
        return 0.2 + 0.8 * n
    return n


def update_prices(w: World):
    """Section 8.1: price follows stock against the target and yesterday's unmet demand."""
    p = w.p
    for b in w.businesses():
        for g in BUSINESS_TYPES[w.btype[b]].outputs:
            cap = w.C[g, b]
            signal = (w.U[g, b] - (w.S[g, b] - p.target_share * cap)) / cap
            price = w.price[g, b] * np.exp(p.price_alpha * signal)
            w.price[g, b] = np.clip(price, w.merchant_buy_price(g), w.merchant_price(g))
    w.last_U[:] = w.U
    w.unmet_week.append(w.U.sum(axis=1) + w.imported_today)
    w.U[:] = 0
    w.imported_today[:] = 0


def marginal_price(w: World, b: int, g: int) -> float:
    """What the last unit sells for: the merchant's buy price if the business exported this good in the last 7 days."""
    return w.merchant_buy_price(g) if w.day - w.last_export[g, b] <= 7 else w.price[g, b]


def worker_value(w: World, b: int) -> float:
    """What one more worker adds each day: cycles × (output value − input cost), at the marginal price."""
    t = BUSINESS_TYPES[w.btype[b]]
    hourly = w.wage[b] / w.p.hours
    out = sum(u * marginal_price(w, b, g) for g, u in t.outputs.items())
    cost = 0.0
    for g, u in t.inputs.items():
        ranked = offers(w, b, g, w.p.order_units, hourly)
        cost += u * (ranked[0][0] if ranked else np.inf)
    return t.cycles_per_worker * (out - cost)


def average_value(w: World, b: int) -> float:
    history = w.value_history[b]
    return float(np.mean(history)) if history else worker_value(w, b)


def update_staff(w: World):
    """Hiring on the average worker value: at most one worker more or less every `staff_review_days`."""
    p = w.p
    for b in w.businesses():
        if (w.day + b) % p.staff_review_days:
            continue
        t = BUSINESS_TYPES[w.btype[b]]
        g = next(iter(t.outputs))
        staff = w.employees(b)
        value = average_value(w, b)
        used = float(np.mean(w.utilization[b])) if w.utilization[b] else 1.0
        if value > w.wage[b] * (1 + p.hire_margin) and used > p.hire_above_utilization:
            w.staff_target[b] = min(t.jobs, len(staff) + 1)
        elif value < w.wage[b] * (1 - p.hire_margin) and len(staff) > 1:
            w.staff_target[b] = len(staff) - 1
            w.employer[staff[-1]] = -1
        w.staff_target[b] = max(w.staff_target[b], 1)


def update_wages(w: World):
    """Sticky wages: up while a job stays open and a worker earns more than the wage; down only after weeks of losses."""
    p = w.p
    for b in w.businesses():
        w.value_history[b].append(worker_value(w, b))
        value = average_value(w, b)
        recent = list(w.profit[b])[-p.wage_cut_after_loss_days:]
        losing = len(recent) == p.wage_cut_after_loss_days and sum(recent) < 0
        if w.vacancies(b) > 0 and value > w.wage[b]:
            multiple = np.clip((value / w.wage[b] - 1) / p.wage_gap_scale, 1, p.wage_step_max_multiple)
            w.wage[b] *= 1 + p.wage_step * multiple
        elif losing and value < w.wage[b]:
            w.wage[b] *= 1 - p.wage_step / 2
        w.wage[b] = max(w.wage[b], p.wage_floor)


def close_losers(w: World):
    """A family closes a business when its value to the family is negative for `close_after_loss_weeks` weeks in a row.
    Value to the family = the business's own profit + what the family's other businesses saved by buying from it instead
    of from the next-best seller. The family pays for the demolition."""
    p = w.p
    days = 7 * p.close_after_loss_weeks
    for b in w.businesses():
        history = list(w.family_value[b])
        if w.day - w.created[b] < p.close_min_age_days or len(history) < days:
            continue
        weeks = [sum(history[-days:][i : i + 7]) for i in range(0, days, 7)]
        if all(week < 0 for week in weeks):
            t = BUSINESS_TYPES[w.btype[b]]
            cost = p.demolition_share * t.build_money
            w.families[w.owner[b]]["treasury"] -= cost
            w.flows["demolition"] += cost
            w.flows[f"closed {t.name}"] += 1
            for person in w.employees(b):
                w.employer[person] = -1
            w.kind[b] = 0
            w.btype[b] = ""
            w.owner[b] = -1


def update_rents(w: World):
    """Sticky rents: every `rent_review_days`, raise the rent of a house that stayed full, lower it only when its occupancy
    fell compared with the period before (or is below half)."""
    p = w.p
    window = p.rent_review_days
    for i, h in enumerate(w.houses):
        h.occupancy.append(len(h.tenants) / h.capacity)
        if (w.day + i) % window or len(h.occupancy) < 2 * window:
            continue
        history = list(h.occupancy)
        now, before = float(np.mean(history[-window:])), float(np.mean(history[-2 * window : -window]))
        if now >= p.raise_rent_above_occupancy:
            h.rent *= 1 + p.rent_step
        elif now < before - 0.02 or now < p.lower_rent_below_occupancy:
            h.rent = max(h.rent * (1 - p.rent_step), p.rent_floor)


def offers(w: World, buyer: int, good: int, units: float, hourly: float) -> list[tuple[float, int]]:
    """Sellers of `good`, cheapest first, by price + the buyer's travel cost for each unit (section 6.6)."""
    ranked = []
    for s in w.sellers(good):
        if s == buyer:
            continue
        ranked.append((w.price[good, s] + 2 * w.travel(buyer, s) * hourly / units, s))
    if w.merchant_has(good):
        ranked.append((w.merchant_price(good) + 2 * w.travel(buyer, w.merchant) * hourly / units, w.merchant))
    return sorted(ranked)


def job_score(w: World, person: int, b: int) -> float:
    commute = 2 * float(np.linalg.norm(w.pos[person] - w.pos[b])) / w.p.speed_km_h
    return w.wage[b] * (1 - commute / w.p.hours)


def open_jobs(w: World) -> list[int]:
    return [int(b) for b in w.businesses() if w.vacancies(b) > 0]


def choose_jobs(w: World):
    p = w.p
    for person in w.rng.permutation(w.people()):
        current = w.employer[person]
        if current >= 0 and (w.day + person) % p.review_days:
            continue
        jobs = open_jobs(w)
        if not jobs:
            continue
        best = max(jobs, key=lambda b: job_score(w, person, b))
        if current < 0 or job_score(w, person, best) > job_score(w, person, current) * (1 + p.job_switch):
            w.employer[person] = best
            w.jobless_days[person] = 0


def home_cost(w: World, person: int, h: int) -> float:
    house = w.houses[h]
    job = w.employer[person]
    if job < 0:
        return house.rent
    hourly = w.wage[job] / w.p.hours
    return house.rent + 2 * float(np.linalg.norm(house.pos - w.pos[job])) / w.p.speed_km_h * hourly


def move_in(w: World, person: int, h: int):
    old = w.home[person]
    if old >= 0:
        w.houses[old].tenants.discard(person)
    w.houses[h].tenants.add(person)
    w.home[person] = h
    w.pos[person] = w.houses[h].pos


def free_homes(w: World) -> list[int]:
    return [i for i, h in enumerate(w.houses) if len(h.tenants) < h.capacity]


def choose_homes(w: World):
    p = w.p
    for person in w.people():
        if (w.day + person) % p.home_review_days:
            continue
        homes = free_homes(w)
        if not homes:
            continue
        best = min(homes, key=lambda h: home_cost(w, person, h))
        if home_cost(w, person, best) < home_cost(w, person, w.home[person]) * (1 - p.job_switch):
            move_in(w, person, best)


def arrivals(w: World):
    """Newcomers each day: more when the best open wage is well above the outside wage."""
    p = w.p
    w.blocked_by_homes = 0
    jobs = [b for b in open_jobs(w) if w.wage[b] >= p.outside_wage]
    if not jobs:
        return
    best = max(w.wage[b] for b in jobs)
    expected = min(p.arrivals_per_day + p.arrival_wage_gain * (best / p.outside_wage - 1), p.arrivals_max_per_day)
    fraction = expected - int(expected)
    count = int(expected) + int(fraction > 0 and w.rng.random() < fraction)
    for _ in range(count):
        jobs, homes = [b for b in open_jobs(w) if w.wage[b] >= p.outside_wage], free_homes(w)
        if not jobs:
            return
        if not homes:
            w.blocked_by_homes += 1
            return
        person = w.add_person(p.newcomer_money)
        w.flows["arrivals"] += p.newcomer_money
        move_in(w, person, homes[0])
        best_job = max(jobs, key=lambda b: job_score(w, person, b))
        w.employer[person] = best_job
        move_in(w, person, min(free_homes(w) + [w.home[person]], key=lambda h: home_cost(w, person, h)))


def departures(w: World):
    p = w.p
    for person in w.people():
        w.hungry_days[person] = w.hungry_days[person] + 1 if w.nourishment[person] < p.hungry_below else 0
        w.jobless_days[person] = w.jobless_days[person] + 1 if w.employer[person] < 0 else 0
        job = w.employer[person]
        low = job >= 0 and w.wage[job] < p.outside_wage
        w.low_wage_days[person] = w.low_wage_days[person] + 1 if low else 0
        reasons = {
            "left hungry": w.hungry_days[person] >= p.leave_after_days,
            "left jobless": w.jobless_days[person] >= p.leave_after_days,
            "left low wage": w.low_wage_days[person] >= p.leave_after_low_wage_days,
        }
        reason = next((r for r, hit in reasons.items() if hit), None)
        if reason:
            w.flows["departures"] += w.money[person]
            w.flows["leavers"] += 1
            w.flows[reason] += 1
            w.remove_person(person)


def average_price(w: World, good: int) -> float:
    sellers = w.sellers(good)
    return float(np.mean([w.price[good, s] for s in sellers])) if sellers else np.nan


def input_cost(w: World, kind: str) -> float:
    """Cost of the inputs of one cycle, at the cheapest offer today."""
    cost = 0.0
    for g, u in BUSINESS_TYPES[kind].inputs.items():
        ranked = offers(w, w.merchant, g, w.p.order_units, 0)
        cost += u * (ranked[0][0] if ranked else np.inf)
    return cost


def business_profit(w: World, kind: str, exports: bool = True) -> float:
    """Section 8.2: expected daily profit of a new business of this type at today's prices. Locally it only gets the
    demand that nobody meets today (unmet demand and imports); an export that pays has no limit. With `exports=False`,
    only the local shortage counts."""
    t = BUSINESS_TYPES[kind]
    good, units = next(iter(t.outputs.items()))
    wage = float(np.mean(w.wage[w.businesses()]))
    local_price = average_price(w, good)
    local_price = w.merchant_price(good) if np.isnan(local_price) else local_price
    local_value = t.cycles_per_worker * (units * local_price - input_cost(w, kind))
    gap = float(np.mean(w.unmet_week, axis=0)[good]) if w.unmet_week else 0.0
    open_capacity = sum(max(t.jobs - len(w.employees(b)), 0) for b in w.businesses(kind)) * t.cycles_per_worker * units
    local_workers = float(np.clip((gap - open_capacity) / (t.cycles_per_worker * units), 0, t.jobs))
    best = local_workers * (local_value - wage)
    export_value = t.cycles_per_worker * (units * w.merchant_buy_price(good) - input_cost(w, kind))
    if exports and export_value > wage:
        best = max(best, t.jobs * (export_value - wage))
    return best - t.land_tax


def house_profit(w: World) -> float:
    """Section 8.2: expected daily profit of a new house. Like a new business, it only gets the demand that nobody meets
    today: newcomers who found no home last week, minus the free places in town."""
    p = w.p
    free = sum(h.capacity for h in w.houses) - len(w.people())
    tenants = float(np.clip(sum(w.blocked_by_homes_week) - free, 0, p.house_capacity))
    rent = float(np.mean([h.rent for h in w.houses]))
    return rent * tenants - p.house_tax


def growth(w: World):
    """Section 8.2: each family builds the candidate with the shortest payback, if it pays back within the limit."""
    p = w.p
    if not p.growth or w.day % p.growth_every:
        return
    timber_price = min(c for c, _ in offers(w, w.merchant, TIMBER, p.order_units, 0))
    for f, family in enumerate(w.families):
        building = [s.kind for s in w.sites]
        candidates = {}
        if "house" not in building:
            candidates["house"] = (p.house_build_money, p.house_build_timber, house_profit(w))
        labor_shortage = bool(open_jobs(w))
        for kind, t in BUSINESS_TYPES.items():
            if kind not in building:
                candidates[kind] = (t.build_money, t.build_timber, business_profit(w, kind, exports=not labor_shortage))
        paybacks = {}
        for kind, (money, timber, profit) in candidates.items():
            if profit > 0:
                paybacks[kind] = (money + timber * timber_price) / profit
        if not paybacks:
            continue
        kind = min(paybacks, key=paybacks.get)
        money, timber, _ = candidates[kind]
        if paybacks[kind] > p.payback_limit_days or family["treasury"] < money + timber * timber_price + p.growth_reserve:
            continue
        if not buy_construction_timber(w, f, timber):
            continue
        own = [b for b in w.businesses() if w.owner[b] == f]
        centre = np.mean([w.pos[b] for b in own], axis=0) if own else np.zeros(2)
        family["treasury"] -= money
        w.flows["construction"] += money
        w.flows[f"built {kind}"] += 1
        w.sites.append(Site(f, kind, centre + w.rng.normal(0, 0.15, 2), p.build_days))
        if kind == "house":
            w.blocked_by_homes_week.clear()


def buy_construction_timber(w: World, family: int, units: float) -> bool:
    remaining = units
    for _, s in offers(w, w.merchant, TIMBER, units, 0):
        available = np.inf if s == w.merchant else w.S[TIMBER, s]
        take = min(remaining, available)
        if take <= 0:
            continue
        price = w.merchant_price(TIMBER) if s == w.merchant else w.price[TIMBER, s]
        w.families[family]["treasury"] -= take * price
        if s == w.merchant:
            w.flows["imports"] += take * price
        else:
            w.S[TIMBER, s] -= take
            w.pay_family(w.owner[s], take * price)
            w.today_profit[s] += take * price
        remaining -= take
        if remaining <= 1e-9:
            return True
    return remaining <= 1e-9


def finish_sites(w: World):
    for site in list(w.sites):
        site.days_left -= 1
        if site.days_left > 0:
            continue
        w.sites.remove(site)
        if site.kind == "house":
            w.add_house(site.owner, site.pos)
        else:
            good = next(iter(BUSINESS_TYPES[site.kind].outputs))
            similar = w.businesses(site.kind)
            price = float(np.mean(w.price[good, similar])) if len(similar) else None
            wage = float(np.mean(w.wage[w.businesses()])) if len(w.businesses()) else None
            w.add_business(site.kind, site.owner, site.pos, price=price, wage=wage)
