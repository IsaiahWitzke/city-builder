use std::f32::consts::PI;

use bevy::prelude::*;

use super::prefabs::{town_road, BUILDING_X, BUILDING_Z, ROAD_Z};
use super::{in_scene, spawn_building, Ctx, Mode, SceneKind, YARD};
use crate::buildings;
use crate::cart::{self, Load};
use crate::effects::{self, Motion};
use crate::lighting::Lighting;
use crate::meeple::{self, Carry, Carrying, Gait, Look, MeepleSpec, Shape};
use crate::prefab::{BuildingKit, Wall};
use crate::SceneStatus;

/// Real seconds for one in-game day at the slowest speed (time-and-pace doc).
const DAY_SECONDS: f32 = 300.0;
/// World units for each real second at the slowest speed (about 3 m/s).
const WALK_SPEED: f32 = 1.0;
const SPEEDS: [f32; 3] = [1.0, 2.0, 3.0];
/// Night is almost instant (time-and-pace doc): 21:30 to 04:30 uses this fraction of the day.
const NIGHT: f32 = 0.03;
const DAY_FROM: f32 = 4.5;
const DAY_HOURS: f32 = 17.0;

/// Day fraction of a clock hour between 04:30 and 21:30.
fn at(hour: f32) -> f32 {
    NIGHT + (hour - DAY_FROM) / DAY_HOURS * (1.0 - NIGHT)
}

/// Clock hour of a day fraction.
fn hour(t: f32) -> f32 {
    if t < NIGHT {
        (DAY_FROM + DAY_HOURS + t / NIGHT * (24.0 - DAY_HOURS)) % 24.0
    } else {
        DAY_FROM + (t - NIGHT) / (1.0 - NIGHT) * DAY_HOURS
    }
}

fn minutes(m: f32) -> f32 {
    m / 60.0 / DAY_HOURS * (1.0 - NIGHT)
}

const WORK_START_HOUR: f32 = 7.0;
const WORK_END_HOUR: f32 = 18.0;

const HOUSE_X: [f32; 4] = [-7.0, -3.0, 1.0, 5.0];
const HOUSE_Z: f32 = 4.0;
const SPAWN: Vec3 = Vec3::new(-19.5, 0.0, ROAD_Z);

#[derive(Resource)]
pub struct DayClock {
    /// Fraction of the day, 0 to 1.
    pub t: f32,
    pub speed: usize,
}

#[derive(Clone)]
struct Path {
    points: Vec<Vec3>,
    lengths: Vec<f32>,
}

impl Path {
    fn new(points: Vec<Vec3>) -> Self {
        let mut lengths = vec![0.0];
        for w in points.windows(2) {
            lengths.push(lengths.last().unwrap() + w[0].distance(w[1]));
        }
        Path { points, lengths }
    }

    fn total(&self) -> f32 {
        *self.lengths.last().unwrap()
    }

    fn sample(&self, distance: f32) -> (Vec3, Vec3) {
        let d = distance.clamp(0.0, self.total());
        let i = self.lengths.partition_point(|&l| l <= d).clamp(1, self.points.len() - 1);
        let (a, b) = (self.points[i - 1], self.points[i]);
        let t = (d - self.lengths[i - 1]) / (self.lengths[i] - self.lengths[i - 1]).max(1e-5);
        (a.lerp(b, t), (b - a).normalize_or(Vec3::Z))
    }
}

#[derive(Clone, Copy)]
enum Spot {
    Hidden,
    Visible { at: Vec3, facing: Vec3, motion: Option<Motion> },
}

#[derive(Clone)]
enum Seg {
    Stay { t0: f32, t1: f32, spot: Spot, carry: Carry, cart_at: Option<(Vec3, Vec3)> },
    Walk { t0: f32, t1: f32, path: Path, carry: Carry, cart: Option<bool> },
}

impl Seg {
    fn range(&self) -> (f32, f32) {
        match self {
            Seg::Stay { t0, t1, .. } | Seg::Walk { t0, t1, .. } => (*t0, *t1),
        }
    }

    fn shifted(mut self, by: f32) -> Self {
        match &mut self {
            Seg::Stay { t0, t1, .. } | Seg::Walk { t0, t1, .. } => {
                *t0 += by;
                *t1 += by;
            }
        }
        self
    }
}

/// Builds a list of segments one after another, from day time `t`.
struct Plan {
    t: f32,
    segs: Vec<Seg>,
}

impl Plan {
    fn new(t: f32) -> Self {
        Plan { t, segs: Vec::new() }
    }

    fn walk(&mut self, from: Vec3, to: Vec3, carry: Carry, cart: Option<bool>) -> &mut Self {
        let path = street_path(from, to);
        let t1 = self.t + path.total() / WALK_SPEED / DAY_SECONDS;
        self.segs.push(Seg::Walk { t0: self.t, t1, path, carry, cart });
        self.t = t1;
        self
    }

    fn stay(&mut self, until: f32, spot: Spot, carry: Carry) -> &mut Self {
        self.segs.push(Seg::Stay { t0: self.t, t1: until, spot, carry, cart_at: None });
        self.t = until;
        self
    }

    fn pause(&mut self, length: f32, at: Vec3, facing: Vec3, carry: Carry, cart_at: Option<(Vec3, Vec3)>) -> &mut Self {
        let t1 = self.t + minutes(length);
        self.segs.push(Seg::Stay { t0: self.t, t1, spot: Spot::Visible { at, facing, motion: None }, carry, cart_at });
        self.t = t1;
        self
    }

    /// Moves all segments so that the last one ends at `end`.
    fn ending_at(self, end: f32) -> Vec<Seg> {
        let by = end - self.t;
        self.segs.into_iter().map(|s| s.shifted(by)).collect()
    }
}

/// Door, then the near lane of the road (east-bound on the north side), along the road, then the door.
fn street_path(from: Vec3, to: Vec3) -> Path {
    let lane = if to.x >= from.x { ROAD_Z - 0.2 } else { ROAD_Z + 0.2 };
    let a = Vec3::new(from.x, 0.0, lane);
    let b = Vec3::new(to.x, 0.0, lane);
    Path::new(vec![from, a, b, to])
}

#[derive(Component)]
struct Agent {
    segs: Vec<Seg>,
    cart: Option<(Entity, Entity)>,
}

#[derive(Clone, Copy)]
struct Workplace {
    door: Vec3,
    visible: Option<(Vec3, Vec3, Motion)>,
}

fn business_door(index: usize, cell_x: f32) -> Vec3 {
    let (_, depth) = buildings::SIZES[index];
    Vec3::new(BUILDING_X[index] + cell_x, 0.0, BUILDING_Z + depth as f32 * 0.5 + 0.18)
}

fn house_door(house: usize, slot: usize) -> Vec3 {
    let x = HOUSE_X[house] + if slot == 0 { 0.5 } else { -0.5 };
    Vec3::new(x, 0.0, HOUSE_Z - 1.0 - 0.18)
}

pub fn plugin(app: &mut App) {
    app.insert_resource(DayClock { t: 0.25, speed: 0 }).add_systems(
        Update,
        (speed_keys, advance_clock, run_agents, day_lighting, status).chain().run_if(in_scene(SceneKind::Day)),
    );
}

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    let start = at(ctx.args.hour.unwrap_or(6.2).clamp(DAY_FROM, DAY_FROM + DAY_HOURS));
    let (work_start, work_end) = (at(WORK_START_HOUR), at(WORK_END_HOUR));
    ctx.commands.insert_resource(DayClock { t: start, speed: 0 });

    ctx.town_grass(root);
    town_road(ctx, root, ROAD_Z, None, BuildingKit::Town);
    for (k, ((width, depth), x)) in buildings::SIZES.into_iter().zip(BUILDING_X).enumerate() {
        let size = Vec2::new(width as f32 + 2.4, ROAD_Z - BUILDING_Z + depth as f32 * 0.5 - ROAD_WIDTH_HALF);
        ctx.plane(root, size, Vec3::new(x, 0.002, BUILDING_Z - depth as f32 * 0.5 + size.y * 0.5), YARD);
        let builder = buildings::all(BuildingKit::Town).into_iter().nth(k).unwrap();
        spawn_building(ctx, root, builder, Transform::from_xyz(x, 0.0, BUILDING_Z), Mode::Operating);
    }
    for (k, x) in HOUSE_X.into_iter().enumerate() {
        ctx.plane(root, Vec2::new(3.0, 2.2), Vec3::new(x, 0.002, ROAD_Z + ROAD_WIDTH_HALF + 1.1), YARD);
        let upper = if k % 2 == 0 { Wall::Timber } else { Wall::Stone };
        spawn_building(
            ctx,
            root,
            buildings::house(upper, k % 2 == 1),
            Transform::from_xyz(x, 0.0, HOUSE_Z).with_rotation(Quat::from_rotation_y(PI)),
            Mode::Operating,
        );
    }

    let mill = Workplace { door: business_door(0, -0.5), visible: None };
    let bakery_door = business_door(1, 0.0);
    let oven = Vec3::new(BUILDING_X[1] + 1.9, 0.0, BUILDING_Z + 0.3);
    let bakery_oven = Workplace { door: bakery_door, visible: Some((oven, Vec3::NEG_Z, Motion::Knead)) };
    let bakery = Workplace { door: bakery_door, visible: None };
    let trestle = Vec3::new(BUILDING_X[2], 0.0, BUILDING_Z + 0.62);
    let sawmill_saw = Workplace { door: business_door(2, 0.0), visible: Some((trestle, Vec3::NEG_Z, Motion::Saw)) };
    let sawmill = Workplace { door: business_door(2, 0.9), visible: None };
    let workshop = Workplace { door: business_door(3, -0.5), visible: None };

    struct Worker {
        look: Look,
        home: (usize, usize),
        work: Workplace,
        bread: Option<bool>,
        deliveries: Vec<(f32, Vec3, Load)>,
        stagger: f32,
    }
    let workers = [
        Worker { look: Look::Miller, home: (0, 0), work: mill, bread: Some(true), deliveries: vec![], stagger: 0.0 },
        Worker { look: Look::Miller, home: (0, 1), work: mill, bread: None, deliveries: vec![(9.0, bakery_door, Load::Flour), (13.5, bakery_door, Load::Flour)], stagger: 0.004 },
        Worker { look: Look::Baker, home: (1, 0), work: bakery_oven, bread: None, deliveries: vec![], stagger: 0.008 },
        Worker { look: Look::Baker, home: (1, 1), work: bakery, bread: None, deliveries: vec![], stagger: 0.002 },
        Worker { look: Look::Sawyer, home: (2, 0), work: sawmill_saw, bread: Some(false), deliveries: vec![], stagger: 0.006 },
        Worker { look: Look::Sawyer, home: (2, 1), work: sawmill, bread: None, deliveries: vec![(10.0, workshop.door, Load::Planks), (14.5, workshop.door, Load::Planks)], stagger: 0.0 },
        Worker { look: Look::Carpenter, home: (3, 0), work: workshop, bread: Some(true), deliveries: vec![], stagger: 0.005 },
    ];

    let carries = [Carry::Bread, Carry::Bundle];
    for w in workers {
        let home = house_door(w.home.0, w.home.1);
        let mut morning = Plan::new(0.0);
        if w.bread == Some(true) {
            morning.walk(home, bakery_door, Carry::Nothing, None).pause(6.0, bakery_door, Vec3::NEG_Z, Carry::Nothing, None);
            morning.walk(bakery_door, w.work.door, Carry::Bread, None);
        } else {
            morning.walk(home, w.work.door, Carry::Nothing, None);
        }
        let mut segs = morning.ending_at(work_start - 0.004 - w.stagger);

        let work_spot = match w.work.visible {
            Some((at, facing, motion)) => Spot::Visible { at, facing, motion: Some(motion) },
            None => Spot::Hidden,
        };
        let mut day = Plan::new(segs.last().unwrap().range().1);
        for &(hour, to, _) in &w.deliveries {
            day.stay(at(hour), work_spot, Carry::Nothing);
            let facing = (to - w.work.door).normalize_or(Vec3::X);
            day.walk(w.work.door, to, Carry::Nothing, Some(true));
            day.pause(8.0, to, facing, Carry::Nothing, Some((to + Vec3::new(-0.55 * facing.x.signum(), 0.0, 0.0), facing)));
            day.walk(to, w.work.door, Carry::Nothing, Some(false));
        }
        day.stay(work_end + w.stagger, work_spot, Carry::Nothing);
        if w.bread == Some(false) {
            day.walk(w.work.door, bakery_door, Carry::Nothing, None).pause(6.0, bakery_door, Vec3::NEG_Z, Carry::Nothing, None);
            day.walk(bakery_door, home, Carry::Bread, None);
        } else {
            day.walk(w.work.door, home, Carry::Nothing, None);
        }
        segs.extend(day.segs);

        let load = w.deliveries.first().map(|d| d.2);
        spawn_agent(ctx, root, w.look, &carries, segs, load);
    }

    let empty_home = house_door(3, 1);
    let mut newcomer = Plan::new(at(8.4));
    newcomer.walk(SPAWN, empty_home, Carry::Bundle, None);
    spawn_agent(ctx, root, Look::Traveller, &carries, newcomer.segs, None);

    let mut leaver = Plan::new(at(16.0));
    leaver.walk(empty_home, SPAWN, Carry::Bundle, None);
    spawn_agent(ctx, root, Look::Plain, &carries, leaver.segs, None);

    for (hour, to, load) in [(7.6, business_door(0, 0.5), Load::Grain), (11.0, business_door(2, -0.9), Load::Logs), (14.2, business_door(0, 0.5), Load::Grain)] {
        let mut merchant = Plan::new(at(hour));
        let facing = (to - SPAWN).normalize_or(Vec3::X);
        merchant.walk(SPAWN, to, Carry::Nothing, Some(true));
        merchant.pause(8.0, to, facing, Carry::Nothing, Some((to + Vec3::new(-0.55, 0.0, 0.0), facing)));
        merchant.walk(to, SPAWN, Carry::Nothing, Some(false));
        spawn_agent(ctx, root, Look::Merchant, &carries, merchant.segs, Some(load));
    }
}

const ROAD_WIDTH_HALF: f32 = 0.55;

fn spawn_agent(ctx: &mut Ctx, root: Entity, look: Look, carries: &[Carry], segs: Vec<Seg>, load: Option<Load>) {
    let entity = meeple::spawn(
        &mut ctx.commands,
        &ctx.assets,
        &ctx.meeple,
        root,
        MeepleSpec { look, carries, carrying: Carry::Nothing, shapes: &Shape::ALL, transform: Transform::default() },
    );
    let cart = load.map(|load| {
        let parts = cart::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, &ctx.wood, root, load, None, None);
        ctx.commands.entity(parts.root).insert(Visibility::Hidden);
        (parts.root, parts.load)
    });
    ctx.commands.entity(entity).insert((Agent { segs, cart }, Visibility::Hidden));
}

fn speed_keys(keys: Res<ButtonInput<KeyCode>>, mut clock: ResMut<DayClock>) {
    if keys.just_pressed(KeyCode::Period) {
        clock.speed = (clock.speed + 1).min(SPEEDS.len() - 1);
    }
    if keys.just_pressed(KeyCode::Comma) {
        clock.speed = clock.speed.saturating_sub(1);
    }
}

fn advance_clock(time: Res<Time>, mut clock: ResMut<DayClock>) {
    let speed = SPEEDS[clock.speed];
    clock.t = (clock.t + time.delta_secs() * speed / DAY_SECONDS).rem_euclid(1.0);
}

fn facing(direction: Vec3) -> Quat {
    Quat::from_rotation_y(direction.x.atan2(direction.z))
}

fn run_agents(
    clock: Res<DayClock>,
    time: Res<Time>,
    mut agents: Query<(&Agent, &mut Transform, &mut Visibility, &mut Carrying, &mut Gait)>,
    mut others: Query<(&mut Transform, &mut Visibility), (Without<Agent>, Without<Carrying>)>,
) {
    let t = clock.t;
    for (agent, mut transform, mut visibility, mut carrying, mut gait) in &mut agents {
        let seg = agent.segs.iter().find(|s| {
            let (t0, t1) = s.range();
            t >= t0 && t < t1
        });
        let mut cart_pose: Option<(Vec3, Vec3, bool)> = None;
        let (shown, walking, carry) = match seg {
            None => (false, false, Carry::Nothing),
            Some(Seg::Stay { spot: Spot::Hidden, carry, .. }) => (false, false, *carry),
            Some(Seg::Stay { spot: Spot::Visible { at, facing: f, motion }, carry, cart_at, .. }) => {
                *transform = match motion {
                    Some(motion) => effects::pose(*motion, *at, *f, time.elapsed_secs()),
                    None => Transform::from_translation(*at).with_rotation(facing(*f)),
                };
                if let Some((cart_at, cart_facing)) = cart_at {
                    cart_pose = Some((*cart_at, *cart_facing, true));
                }
                (true, false, *carry)
            }
            Some(Seg::Walk { t0, t1, path, carry, cart }) => {
                let f = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
                let distance = f * path.total();
                let (at, direction) = path.sample(distance);
                *transform = Transform::from_translation(at).with_rotation(facing(direction));
                if let Some(loaded) = cart {
                    let (cart_at, _) = path.sample(distance - 0.55);
                    let (ahead, _) = path.sample(distance - 0.1);
                    cart_pose = Some((cart_at, ahead - cart_at, *loaded));
                }
                (true, true, *carry)
            }
        };
        let wanted = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
        if carrying.0 != carry {
            carrying.0 = carry;
        }
        gait.walking = walking;
        if let Some((cart, load)) = agent.cart {
            if let Ok((mut cart_transform, mut cart_visibility)) = others.get_mut(cart) {
                match cart_pose {
                    Some((at, direction, _)) => {
                        *cart_transform = Transform::from_translation(at).with_rotation(facing(direction));
                        *cart_visibility = Visibility::Inherited;
                    }
                    None => *cart_visibility = Visibility::Hidden,
                }
            }
            if let (Ok((_, mut load_visibility)), Some((_, _, loaded))) = (others.get_mut(load), cart_pose) {
                *load_visibility = if loaded { Visibility::Inherited } else { Visibility::Hidden };
            }
        }
    }
}

/// Sun position and lighting preset from the time of day.
fn day_lighting(clock: Res<DayClock>, mut lighting: ResMut<Lighting>, mut last: Local<(usize, f32)>) {
    let h = hour(clock.t);
    let night = clock.t < NIGHT;
    let preset = if night {
        5
    } else if !(5.3..20.7).contains(&h) {
        4
    } else if h < 8.0 {
        1
    } else if h > 17.0 {
        2
    } else {
        0
    };
    let sun = ((h - 4.5) / 17.0).clamp(0.0, 1.0);
    let (azimuth, elevation) = if night { (NIGHT_AZIMUTH, 35.0) } else { (100.0 - 150.0 * sun, (sun * PI).sin().max(0.07) * 62.0) };
    if last.0 != preset || (last.1 - elevation).abs() > 0.5 || lighting.preset != preset {
        *last = (preset, elevation);
        lighting.preset = preset;
        lighting.azimuth = azimuth;
        lighting.elevation = elevation;
    }
}

const NIGHT_AZIMUTH: f32 = 200.0;

fn status(clock: Res<DayClock>, agents: Query<(&Agent, &Visibility, &Gait)>, mut status: ResMut<SceneStatus>, mut last: Local<String>) {
    let h = hour(clock.t);
    let minutes = (h * 60.0) as u32;
    let phase = match h {
        _ if clock.t < NIGHT => "night (a few seconds)",
        h if h < WORK_START_HOUR => "morning: people go to work, some via the bakery; a newcomer arrives later",
        h if h < WORK_END_HOUR => "work time (bell 07:00-18:00): deliveries by workers and the external merchant",
        _ => "evening: people go home, some via the bakery; an unemployed household left at 16:00",
    };
    let (mut walking, mut visible_work) = (0, 0);
    for (_, visibility, gait) in &agents {
        if gait.walking {
            walking += 1;
        } else if *visibility != Visibility::Hidden {
            visible_work += 1;
        }
    }
    let text = format!(
        "{:02}:{:02}  {phase}   Speed: {}x (, .)   Walking: {walking}   Visible at work or waiting: {visible_work}",
        minutes / 60,
        minutes % 60,
        SPEEDS[clock.speed]
    );
    if *last != text {
        status.0 = text.clone();
        *last = text;
    }
}
