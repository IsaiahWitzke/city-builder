use std::collections::{HashMap, HashSet, VecDeque};
use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::rng::Lcg;
use crate::units::{dir, Edge, End, Roof, Town, BACK, FRONT, LEFT, RIGHT, SIDES};

/// Every Fantasy Town model that a unit can use.
pub const PIECES: [&str; 15] = [
    "wall",
    "wall-door",
    "wall-window-shutters",
    "wall-window-small",
    "wall-wood",
    "wall-wood-window-shutters",
    "wall-wood-window-small",
    "wall-wood-detail-cross",
    "roof-high",
    "roof-high-left",
    "roof-high-right",
    "roof-high-gable",
    "roof-high-corner",
    "roof-high-cornerinner",
    "chimney",
];

/// Height scale of the roof pieces. A 1-unit span puts two half-width slopes on the unit.
const ROOF_Y: f32 = 0.7;
/// Height of the ridge above the top of the walls.
const RIDGE: f32 = ROOF_Y;
/// Gap at a seam, along the ridge.
const SEAM: f32 = 0.05;
/// Chance that two joined units of the same height get a seam between them.
const SEAM_CHANCE: f32 = 0.35;

/// Plain wall, window with shutters, small window.
const MATERIALS: [[&str; 3]; 3] = [
    ["wall", "wall-window-shutters", "wall-window-small"],
    ["wall-wood", "wall-wood-window-shutters", "wall-wood-window-small"],
    ["wall-wood-detail-cross", "wall-wood-window-shutters", "wall-wood-window-small"],
];
pub const MATERIAL_NAMES: [&str; 3] = ["plaster", "timber", "framed"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Look {
    /// Upper storeys.
    pub material: usize,
    pub small_windows: bool,
    pub chimney: bool,
}

impl Look {
    /// The lookup table: timber upper storeys, windows with shutters, no chimney.
    pub const TABLE: Look = Look { material: 1, small_windows: false, chimney: false };
}

/// The WFC result: a look for each unit slot, and the seams between joined units.
#[derive(Default, Clone)]
pub struct Looks {
    pub of: Vec<Look>,
    pub seams: HashSet<(usize, usize)>,
}

pub fn pair(a: usize, b: usize) -> (usize, usize) {
    (a.min(b), a.max(b))
}

impl Looks {
    pub fn seam(&self, a: usize, b: usize) -> bool {
        self.seams.contains(&pair(a, b))
    }
}

fn graph_distances(town: &Town, center: usize) -> HashMap<usize, usize> {
    let mut dist = HashMap::from([(center, 0)]);
    let mut queue = VecDeque::from([center]);
    while let Some(i) = queue.pop_front() {
        let d = dist[&i];
        for n in town.neighbors(i) {
            if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(n) {
                e.insert(d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

fn find(parent: &mut HashMap<usize, usize>, i: usize) -> usize {
    let p = parent[&i];
    if p == i {
        return i;
    }
    let root = find(parent, p);
    parent.insert(i, root);
    root
}

/// One attempt. Units in `free` get new looks; the others keep `previous`. A house is a group of joined
/// units without seams: all its units share one look. Houses across a seam differ in material. The
/// house with the fewest allowed materials is chosen first, as in WFC.
fn solve_once(town: &Town, free: &HashSet<usize>, previous: &Looks, seed: u64, rng: &mut Lcg) -> Option<Looks> {
    let ids: Vec<usize> = town.ids().collect();
    let mut pairs = Vec::new();
    for &i in &ids {
        for n in town.joined(i) {
            if i < n {
                pairs.push((i, n));
            }
        }
    }
    let mut seams = HashSet::new();
    for &(a, b) in &pairs {
        let seam = if free.contains(&a) || free.contains(&b) { rng.next() < SEAM_CHANCE } else { previous.seam(a, b) };
        if seam {
            seams.insert((a, b));
        }
    }

    let mut parent: HashMap<usize, usize> = ids.iter().map(|&i| (i, i)).collect();
    for &(a, b) in pairs.iter().filter(|p| !seams.contains(p)) {
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        parent.insert(ra, rb);
    }
    let mut houses: HashMap<usize, Vec<usize>> = HashMap::new();
    for &i in &ids {
        let root = find(&mut parent, i);
        houses.entry(root).or_default().push(i);
    }

    let mut chosen: HashMap<usize, (usize, bool)> = HashMap::new();
    for (&root, members) in &houses {
        let mut fixed = members.iter().filter(|i| !free.contains(i)).filter_map(|&i| previous.of.get(i)).map(|l| (l.material, l.small_windows));
        if let Some(first) = fixed.next() {
            if fixed.any(|f| f != first) {
                return None;
            }
            chosen.insert(root, first);
        }
    }
    let mut across: HashMap<usize, Vec<usize>> = HashMap::new();
    for &(a, b) in &seams {
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        if ra == rb {
            return None;
        }
        across.entry(ra).or_default().push(rb);
        across.entry(rb).or_default().push(ra);
    }
    for (root, others) in &across {
        if let Some(&(m, _)) = chosen.get(root)
            && others.iter().any(|o| chosen.get(o).is_some_and(|&(n, _)| n == m)) {
                return None;
            }
    }

    let allowed = |root: usize, chosen: &HashMap<usize, (usize, bool)>| -> Vec<usize> {
        let taken: Vec<usize> = across.get(&root).into_iter().flatten().filter_map(|o| chosen.get(o).map(|&(m, _)| m)).collect();
        (0..MATERIALS.len()).filter(|m| !taken.contains(m)).collect()
    };
    let mut open: Vec<usize> = houses.keys().copied().filter(|r| !chosen.contains_key(r)).collect();
    open.sort();
    while !open.is_empty() {
        let k = (0..open.len())
            .min_by(|&a, &b| {
                let ka = allowed(open[a], &chosen).len() as f32 + rng.next() * 0.5;
                let kb = allowed(open[b], &chosen).len() as f32 + rng.next() * 0.5;
                ka.total_cmp(&kb)
            })
            .unwrap();
        let root = open.swap_remove(k);
        let options = allowed(root, &chosen);
        if options.is_empty() {
            return None;
        }
        chosen.insert(root, (options[rng.below(options.len())], rng.next() < 0.5));
    }

    let mut of = vec![Look::TABLE; town.slots()];
    for (root, members) in &houses {
        let (material, small_windows) = chosen[root];
        let mut sorted = members.clone();
        sorted.sort();
        let chimney = sorted[Lcg(seed ^ (sorted[0] as u64).wrapping_mul(2654435761)).below(sorted.len())];
        for &i in members {
            of[i] = Look { material, small_windows, chimney: i == chimney };
        }
    }
    Some(Looks { of, seams })
}

/// Solves all units, or with `previous = Some((looks, center))` only the units near `center`; the
/// others keep their looks. The solved area grows until a solution exists.
pub fn solve(town: &Town, previous: Option<(&Looks, usize)>, seed: u64) -> Looks {
    let ids: Vec<usize> = town.ids().collect();
    let empty = Looks::default();
    let (old, dist) = match previous {
        Some((looks, center)) if town.get(center).is_some() => (looks, graph_distances(town, center)),
        _ => (&empty, HashMap::new()),
    };
    let radii: Vec<usize> = if dist.is_empty() { vec![usize::MAX] } else { (2..=ids.len() + 1).collect() };
    for radius in radii {
        let free: HashSet<usize> = ids
            .iter()
            .copied()
            .filter(|i| dist.is_empty() || dist.get(i).is_some_and(|&d| d <= radius) || old.of.len() <= *i)
            .collect();
        for attempt in 0..12u64 {
            let mut rng = Lcg(seed.wrapping_mul(7919).wrapping_add(radius.min(1 << 20) as u64 * 104729 + attempt));
            if let Some(looks) = solve_once(town, &free, old, seed, &mut rng) {
                return looks;
            }
        }
        if free.len() == ids.len() {
            break;
        }
    }
    Looks { of: vec![Look::TABLE; town.slots()], seams: HashSet::new() }
}

/// The models of one unit, in the unit's frame: x from -0.5 (left) to 0.5 (right), z from -0.5 (back)
/// to 0.5 (front). All pieces deform with the footprint.
#[derive(Default)]
pub struct Parts(pub Vec<(&'static str, Transform)>);

impl Parts {
    fn add(&mut self, name: &'static str, transform: Transform) {
        self.0.push((name, transform));
    }

    fn wall(&mut self, name: &'static str, side: usize, storey: u32) {
        let yaw = [0.0, PI, -FRAC_PI_2, FRAC_PI_2][side] - FRAC_PI_2;
        self.add(name, Transform::from_xyz(0.0, storey as f32, 0.0).with_rotation(Quat::from_rotation_y(yaw)));
    }

    /// A `roof-high` slope over `across` x `along`, with its eave toward `eave` and gable ends toward the
    /// directions in `gables`.
    fn slope(&mut self, y: f32, center: Vec2, eave: Vec2, across: f32, along: f32, gables: &[Vec2]) {
        let rotation = Quat::from_rotation_y(angle(Vec2::NEG_X) - angle(eave));
        let plus_z = rotation * Vec3::Z;
        let plus_z = Vec2::new(plus_z.x, plus_z.z);
        let right = gables.iter().any(|g| g.dot(plus_z) > 0.5);
        let left = gables.iter().any(|g| g.dot(plus_z) < -0.5);
        let name = match (left, right) {
            (true, true) => "roof-high-gable",
            (true, false) => "roof-high-left",
            (false, true) => "roof-high-right",
            (false, false) => "roof-high",
        };
        let transform = Transform::from_xyz(center.x, y, center.y).with_rotation(rotation).with_scale(Vec3::new(across, ROOF_Y, along));
        self.add(name, transform);
    }

    /// A corner piece over the quarter at `center`, turned so that its local `local` direction points
    /// to `world`.
    fn quarter(&mut self, name: &'static str, y: f32, center: Vec2, local: Vec2, world: Vec2) {
        let rotation = Quat::from_rotation_y(angle(local) - angle(world));
        self.add(name, Transform::from_xyz(center.x, y, center.y).with_rotation(rotation).with_scale(Vec3::new(0.5, ROOF_Y, 0.5)));
    }
}

/// Angle of a direction in x/z, matching `Quat::from_rotation_y` (it turns angles down by its angle).
fn angle(v: Vec2) -> f32 {
    v.y.atan2(v.x)
}

/// The side with the door: a side on a road, else the front, else any open side.
fn door_side(edges: &[Edge; 4]) -> Option<usize> {
    [FRONT, LEFT, RIGHT, BACK]
        .into_iter()
        .find(|&s| edges[s] == Edge::Road)
        .or_else(|| [FRONT, LEFT, RIGHT, BACK].into_iter().find(|&s| edges[s] == Edge::Open))
}

pub fn parts(town: &Town, looks: &Looks, wfc: bool, i: usize) -> Parts {
    let mut out = Parts::default();
    let h = town.unit(i).height;
    let edges = town.edges(i);
    let look = if wfc { looks.of.get(i).copied().unwrap_or(Look::TABLE) } else { Look::TABLE };
    let window = if look.small_windows { 2 } else { 1 };
    let upper = MATERIALS[look.material];
    let ground = MATERIALS[0];
    let door = door_side(&edges);

    for storey in 0..h as u32 {
        let names = if storey == 0 { ground } else { upper };
        for side in SIDES {
            let name = match edges[side] {
                Edge::Road | Edge::Open if storey == 0 && door == Some(side) => "wall-door",
                Edge::Road | Edge::Open => names[window],
                Edge::Cell(n, _) if town.unit(n).height as u32 <= storey => names[0],
                Edge::Cell(..) => continue,
            };
            out.wall(name, side, storey);
        }
    }

    let y = h as f32;
    let seam_on = |side: usize| wfc && matches!(edges[side], Edge::Cell(n, _) if looks.seam(i, n));
    let end = |side: usize| town.end(i, side, seam_on(side));
    let roof = town.roof(i);
    match roof {
        Roof::AlongX | Roof::AlongZ => {
            let (ends, eaves) = if roof == Roof::AlongX { ([LEFT, RIGHT], [FRONT, BACK]) } else { ([FRONT, BACK], [LEFT, RIGHT]) };
            let gables: Vec<Vec2> = ends.iter().filter(|&&s| end(s) == End::Gable).map(|&s| dir(s)).collect();
            let mut along = 1.0;
            let mut shift = Vec2::ZERO;
            for &s in &ends {
                if end(s) == End::Seam {
                    along -= SEAM;
                    shift -= dir(s) * SEAM * 0.5;
                }
            }
            for eave in eaves {
                out.slope(y, dir(eave) * 0.25 + shift, dir(eave), 0.5, along, &gables);
            }
        }
        Roof::Turn => {
            let arm = dir(town.arm_side(i));
            let road = -arm;
            out.quarter("roof-high-corner", y, (road + Vec2::Y) * 0.25, Vec2::new(1.0, -1.0), arm + Vec2::NEG_Y);
            out.quarter("roof-high-cornerinner", y, (arm + Vec2::NEG_Y) * 0.25, Vec2::new(-1.0, 1.0), arm + Vec2::NEG_Y);
            out.slope(y, (arm + Vec2::Y) * 0.25, Vec2::Y, 0.5, 0.5, &[]);
            out.slope(y, (road + Vec2::NEG_Y) * 0.25, road, 0.5, 0.5, &[]);
        }
    }

    if look.chimney && wfc {
        let at = match roof {
            Roof::AlongX => Vec2::new(0.25, 0.0),
            Roof::AlongZ => Vec2::new(0.0, -0.25),
            Roof::Turn => Vec2::ZERO,
        };
        out.add("chimney", Transform::from_xyz(at.x, y + RIDGE - 0.45, at.y).with_scale(Vec3::splat(0.6)));
    }
    out
}
