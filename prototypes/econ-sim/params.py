from dataclasses import dataclass, field

GOODS = ["grain", "flour", "bread", "logs", "timber", "furniture"]
GRAIN, FLOUR, BREAD, LOGS, TIMBER, FURNITURE = range(len(GOODS))


@dataclass(frozen=True)
class BusinessType:
    name: str
    inputs: dict
    outputs: dict
    cycles_per_worker: float
    jobs: int
    land_tax: float
    build_money: float
    build_timber: float


BUSINESS_TYPES = {
    "mill": BusinessType("mill", {GRAIN: 1}, {FLOUR: 1}, 2.0, 2, 0.5, 60, 15),
    "bakery": BusinessType("bakery", {FLOUR: 1}, {BREAD: 4}, 1.0, 3, 0.5, 60, 15),
    "sawmill": BusinessType("sawmill", {LOGS: 1}, {TIMBER: 2}, 1.5, 2, 0.5, 60, 10),
    "workshop": BusinessType("workshop", {TIMBER: 3}, {FURNITURE: 1}, 0.25, 3, 0.5, 60, 15),
}


@dataclass
class Params:
    days: int = 240
    seed: int = 1

    reference_price: dict = field(
        default_factory=lambda: {GRAIN: 0.25, FLOUR: 3.0, BREAD: 2.0, LOGS: 0.25, TIMBER: 1.9, FURNITURE: 50.0}
    )
    merchant_sell: float = 2.0
    merchant_buy: float = 0.5
    imported: tuple = (GRAIN, LOGS)

    hours: float = 10.0
    speed_km_h: float = 4.0

    decay: float = 0.3
    gain: float = 0.3
    productivity_curve: str = "linear"

    start_wage: float = 4.0
    wage_step: float = 0.02
    wage_gap_scale: float = 0.25
    wage_step_max_multiple: float = 5.0
    wage_floor: float = 1.0

    price_alpha: float = 0.05
    target_share: float = 0.5
    capacity: dict = field(default_factory=lambda: {GRAIN: 40, FLOUR: 40, BREAD: 40, LOGS: 40, TIMBER: 40, FURNITURE: 8})
    order_units: float = 10.0
    reorder_share: float = 0.5
    export_above_share: float = 0.85
    export_down_to_share: float = 0.7

    house_capacity: int = 5
    house_tax: float = 0.2
    start_rent: float = 1.0
    rent_step: float = 0.05
    rent_floor: float = 0.1
    rent_review_days: int = 28
    raise_rent_above_occupancy: float = 0.95
    lower_rent_below_occupancy: float = 0.5
    home_review_days: int = 28

    hire_margin: float = 0.1
    staff_review_days: int = 10
    hire_above_utilization: float = 0.9
    value_average_days: int = 7
    wage_cut_after_loss_days: int = 21
    close_after_loss_weeks: int = 8
    close_min_age_days: int = 60
    demolition_share: float = 0.25

    review_days: int = 5
    supplier_switch: float = 0.05
    job_switch: float = 0.10

    bread_capacity: float = 10.0
    bread_purchase: float = 2.0
    reserve_days: float = 3.0
    hungry_below: float = 0.45
    leave_after_days: int = 3

    arrivals_per_day: int = 1
    arrival_wage_gain: float = 4.0
    arrivals_max_per_day: int = 5
    newcomer_money: float = 10.0
    outside_wage: float = 3.0
    leave_after_low_wage_days: int = 30

    growth: bool = False
    growth_every: int = 7
    growth_reserve: float = 100.0
    payback_limit_days: float = 120.0
    house_build_money: float = 40.0
    house_build_timber: float = 10.0
    build_days: int = 5

    grain_shock: tuple | None = None
