import numpy as np

from params import BREAD, BUSINESS_TYPES, FURNITURE, GOODS
from rules import (
    arrivals,
    average_price,
    choose_homes,
    close_losers,
    choose_jobs,
    departures,
    finish_sites,
    growth,
    offers,
    open_jobs,
    productivity,
    update_prices,
    update_rents,
    update_staff,
    update_wages,
)
from world import World


class Wallet:
    """Where a buyer's money comes from: a family treasury (business) or a person's own money."""

    def __init__(self, w: World, agent: int):
        self.w, self.agent = w, agent
        self.business = w.owner[agent] >= 0

    def balance(self) -> float:
        if self.business:
            return np.inf
        return max(self.w.money[self.agent], 0.0)

    def spend(self, amount: float):
        if self.business:
            self.w.families[self.w.owner[self.agent]]["treasury"] -= amount
            self.w.today_profit[self.agent] -= amount
        else:
            self.w.money[self.agent] -= amount


def buy(w: World, buyer: int, good: int, units: float, hourly: float, preferred: int | None = None) -> float:
    """The buyer collects from the cheapest sellers (section 6.6). Returns the units bought."""
    ranked = offers(w, buyer, good, units, hourly)
    cost = {s: c for c, s in ranked}
    ranking = [s for _, s in ranked]
    if preferred in ranking:
        ranking.remove(preferred)
        ranking.insert(0, preferred)
    wallet = Wallet(w, buyer)
    remaining = units
    for i, s in enumerate(ranking):
        merchant = s == w.merchant
        price = w.merchant_price(good) if merchant else w.price[good, s]
        available = np.inf if merchant else w.S[good, s]
        if i == 0 and not merchant and available < remaining:
            w.U[good, s] += remaining - available
        take = min(remaining, available, wallet.balance() / price)
        if take <= 1e-9:
            if wallet.balance() <= 1e-9:
                break
            continue
        wallet.spend(take * price)
        w.S[good, buyer] += take
        if merchant:
            w.flows["imports"] += take * price
            w.imported_today[good] += take
        else:
            w.S[good, s] -= take
            w.pay_family(w.owner[s], take * price)
            w.today_profit[s] += take * price
            if wallet.business and w.owner[buyer] == w.owner[s]:
                outside = [c for c, o in ranked if o == w.merchant or w.owner[o] != w.owner[buyer]]
                alternative = min(outside) if outside else w.merchant_price(good)
                w.today_saving[s] += take * (alternative - cost[s])
        if wallet.business:
            w.travel_hours[buyer] += 2 * w.travel(buyer, s)
        remaining -= take
        if remaining <= 1e-9:
            break
    return units - remaining


def procurement(w: World):
    p = w.p
    for b in w.rng.permutation(w.businesses()):
        hourly = w.wage[b] / p.hours
        for g in BUSINESS_TYPES[w.btype[b]].inputs:
            if w.S[g, b] >= p.reorder_share * w.C[g, b]:
                continue
            units = min(p.order_units, w.C[g, b] - w.S[g, b])
            key = (int(b), g)
            ranked = offers(w, b, g, units, hourly)
            if not ranked:
                continue
            if key not in w.supplier or (w.day + b) % p.review_days == 0:
                cost = dict((s, c) for c, s in ranked)
                best_cost, best = ranked[0]
                current = w.supplier.get(key)
                if current not in cost or best_cost < cost[current] * (1 - p.supplier_switch):
                    w.supplier[key] = best
            buy(w, b, g, units, hourly, w.supplier.get(key))


def household_purchases(w: World):
    p = w.p
    bread_price = average_price(w, BREAD)
    bread_price = w.merchant_price(BREAD) if np.isnan(bread_price) else bread_price
    for person in w.rng.permutation(w.people()):
        job = w.employer[person]
        hourly = w.wage[job] / p.hours if job >= 0 else 0.0
        if w.S[BREAD, person] < 1:
            buy(w, person, BREAD, p.bread_purchase, hourly)
        rent = w.houses[w.home[person]].rent if w.home[person] >= 0 else 0.0
        reserve = p.reserve_days * (bread_price + rent)
        ranked = offers(w, person, FURNITURE, 1, hourly)
        if ranked and w.money[person] - ranked[0][0] > reserve:
            bought = buy(w, person, FURNITURE, 1, hourly)
            w.S[FURNITURE, person] = 0
            w.flows["furniture bought"] += bought


def exports(w: World):
    p = w.p
    for b in w.businesses():
        for g in BUSINESS_TYPES[w.btype[b]].outputs:
            target = p.target_share * w.C[g, b]
            at_floor = w.price[g, b] <= w.merchant_buy_price(g) * 1.001
            if at_floor and w.S[g, b] > target:
                units = w.S[g, b] - target
            elif w.S[g, b] > p.export_above_share * w.C[g, b]:
                units = w.S[g, b] - p.export_down_to_share * w.C[g, b]
            else:
                continue
            revenue = units * w.merchant_buy_price(g)
            w.last_export[g, b] = w.day
            w.S[g, b] -= units
            w.pay_family(w.owner[b], revenue)
            w.today_profit[b] += revenue
            w.flows["exports"] += revenue


def production(w: World):
    p = w.p
    q = productivity(w, w.nourishment)
    w.produced[:] = 0
    for b in w.businesses():
        t = BUSINESS_TYPES[w.btype[b]]
        labor = float(q[w.employees(b)].sum())
        production_labor = max(0.0, labor - w.travel_hours[b] / p.hours)
        possible = t.cycles_per_worker * production_labor
        x = possible
        for g, u in t.inputs.items():
            x = min(x, w.S[g, b] / u)
        for g, u in t.outputs.items():
            x = min(x, (w.C[g, b] - w.S[g, b]) / u)
        x = max(x, 0.0)
        w.utilization[b].append(x / possible if possible > 0 else 1.0)
        for g, u in t.inputs.items():
            w.S[g, b] -= x * u
        for g, u in t.outputs.items():
            w.S[g, b] += x * u
            w.produced[g, b] = x * u
    people = w.people()
    eaten = np.minimum(1.0, w.S[BREAD, people])
    w.S[BREAD, people] -= eaten
    w.nourishment[people] = np.clip(w.nourishment[people] - p.decay + p.gain * eaten, 0, 1)
    w.flows["bread eaten"] += float(eaten.sum())


def money(w: World):
    p = w.p
    for b in w.businesses():
        staff = w.employees(b)
        cost = w.wage[b] * len(staff)
        w.families[w.owner[b]]["treasury"] -= cost
        w.today_profit[b] -= cost
        w.money[staff] += w.wage[b]
        tax = BUSINESS_TYPES[w.btype[b]].land_tax
        w.families[w.owner[b]]["treasury"] -= tax
        w.today_profit[b] -= tax
        w.flows["land tax"] += tax
    for person in w.people():
        h = w.home[person]
        if h < 0:
            continue
        rent = min(max(w.money[person], 0.0), w.houses[h].rent)
        w.money[person] -= rent
        w.pay_family(w.houses[h].owner, rent)
    for house in w.houses:
        w.families[house.owner]["treasury"] -= p.house_tax
        w.flows["land tax"] += p.house_tax
    for b in w.businesses():
        w.profit[b].append(w.today_profit[b])
        w.family_value[b].append(w.today_profit[b] + w.today_saving[b])
    w.today_profit[:] = 0
    w.today_saving[:] = 0


def day(w: World):
    w.travel_hours[:] = 0
    update_prices(w)
    update_staff(w)
    update_wages(w)
    update_rents(w)
    choose_jobs(w)
    choose_homes(w)

    procurement(w)
    household_purchases(w)
    exports(w)
    production(w)
    money(w)

    close_losers(w)
    departures(w)
    arrivals(w)
    w.blocked_by_homes_week.append(w.blocked_by_homes)
    finish_sites(w)
    growth(w)
    record(w)
    w.day += 1


def record(w: World):
    h = w.history
    people = w.people()
    businesses = w.businesses()
    h["day"].append(w.day)
    h["population"].append(len(people))
    h["employed"].append(int(sum(w.employer[people] >= 0)))
    h["jobs"].append(sum(BUSINESS_TYPES[w.btype[b]].jobs for b in businesses))
    h["homes"].append(sum(house.capacity for house in w.houses))
    h["nourishment avg"].append(float(w.nourishment[people].mean()) if len(people) else np.nan)
    h["nourishment min"].append(float(w.nourishment[people].min()) if len(people) else np.nan)
    h["wage avg"].append(float(w.wage[businesses].mean()))
    h["rent avg"].append(float(np.mean([house.rent for house in w.houses])))
    h["occupancy"].append(len(people) / max(1, sum(house.capacity for house in w.houses)))
    h["open jobs"].append(len(open_jobs(w)))
    for g, name in enumerate(GOODS):
        h[f"price {name}"].append(average_price(w, g))
        h[f"made {name}"].append(float(w.produced[g].sum()))
        h[f"stock {name}"].append(float(w.S[g, businesses].sum()))
    for f, family in enumerate(w.families):
        h[f"treasury {family['name']}"].append(family["treasury"])
    h["money people"].append(float(w.money[people].sum()))
    h["money total"].append(w.total_money())
    for key in [
        "imports", "exports", "land tax", "construction", "arrivals", "departures", "leavers",
        "left hungry", "left jobless", "left low wage", "furniture bought", "bread eaten", "demolition",
    ] + [f"closed {kind}" for kind in BUSINESS_TYPES]:
        h[f"cumulative {key}"].append(w.flows[key])
    for kind in BUSINESS_TYPES:
        h[f"count {kind}"].append(len(w.businesses(kind)))
    h["count house"].append(len(w.houses))
