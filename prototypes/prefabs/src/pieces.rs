use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::block::{dir, Block, Edge, End, Roof, BACK, FRONT, LEFT, RIGHT, SIDES};
use crate::kit::Pack;
use crate::rng::Lcg;

/// Every Fantasy Town model that a cell can use.
pub const PIECES: [&str; 16] = [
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
    "tree",
];

/// Height scale of the roof pieces. A 1-cell span puts two half-width slopes on the cell.
const ROOF_Y: f32 = 0.7;
/// Height of the ridge above the top of the walls.
const RIDGE: f32 = ROOF_Y;
/// Gap at a seam, along the ridge.
const SEAM: f32 = 0.05;

/// Plain wall, window with shutters, small window.
const MATERIALS: [[&str; 3]; 3] = [
    ["wall", "wall-window-shutters", "wall-window-small"],
    ["wall-wood", "wall-wood-window-shutters", "wall-wood-window-small"],
    ["wall-wood-detail-cross", "wall-wood-window-shutters", "wall-wood-window-small"],
];
pub const MATERIAL_NAMES: [&str; 3] = ["plaster", "timber", "framed"];

/// The WFC choice for one cell: upper wall material, window type, chimney, a seam on the edge to the
/// next cell, and a helper bit `seen` (a chimney is on this cell or before it in the same house).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Module(u8);

impl Module {
    const COUNT: u8 = 48;
    /// The lookup table: timber upper storeys, windows with shutters, no chimney, no seam.
    pub const TABLE: Module = Module(16);

    pub fn material(self) -> usize {
        (self.0 >> 4) as usize
    }

    pub fn small_windows(self) -> bool {
        self.0 & 8 != 0
    }

    pub fn chimney(self) -> bool {
        self.0 & 4 != 0
    }

    pub fn seam(self) -> bool {
        self.0 & 2 != 0
    }

    fn seen(self) -> bool {
        self.0 & 1 != 0
    }

    fn weight(self) -> f32 {
        (if self.chimney() { 0.3 } else { 0.7 }) * (if self.seam() { 0.35 } else { 0.65 })
    }
}

fn joined_to_next(block: &Block, heights: &[u8], i: usize) -> bool {
    heights[i] > 0 && heights[i] == heights[block.next(i)]
}

fn allowed(block: &Block, heights: &[u8], i: usize, m: Module) -> bool {
    if heights[i] == 0 {
        return m == Module(0);
    }
    !(m.chimney() && !m.seen()) && !(m.seam() && !joined_to_next(block, heights, i))
}

/// `a` is the cell before `b` in the ring.
fn compatible(a: Module, b: Module, joinable: bool) -> bool {
    if !joinable || a.seam() {
        let materials = !joinable || a.material() != b.material();
        return !(a.seam() && !joinable) && materials && b.seen() == b.chimney();
    }
    a.material() == b.material() && a.small_windows() == b.small_windows() && !(a.seen() && b.chimney()) && b.seen() == (a.seen() || b.chimney())
}

fn options(domain: u64) -> impl Iterator<Item = Module> {
    (0..Module::COUNT).filter(move |&k| domain & (1 << k) != 0).map(Module)
}

fn propagate(block: &Block, heights: &[u8], domains: &mut [u64], mut queue: Vec<usize>) -> bool {
    while let Some(c) = queue.pop() {
        for (n, c_first) in [(block.next(c), true), (block.prev(c), false)] {
            let joinable = if c_first { joined_to_next(block, heights, c) } else { joined_to_next(block, heights, n) };
            let mut kept = 0;
            for on in options(domains[n]) {
                let fits = options(domains[c]).any(|oc| if c_first { compatible(oc, on, joinable) } else { compatible(on, oc, joinable) });
                if fits {
                    kept |= 1 << on.0;
                }
            }
            if kept != domains[n] {
                if kept == 0 {
                    return false;
                }
                domains[n] = kept;
                queue.push(n);
            }
        }
    }
    true
}

fn solve_once(block: &Block, heights: &[u8], mut domains: Vec<u64>, rng: &mut Lcg) -> Option<Vec<Module>> {
    let all = (0..domains.len()).collect();
    if !propagate(block, heights, &mut domains, all) {
        return None;
    }
    loop {
        let open = (0..domains.len())
            .filter(|&i| domains[i].count_ones() > 1)
            .min_by(|&a, &b| {
                let ka = domains[a].count_ones() as f32 + rng.next() * 0.5;
                let kb = domains[b].count_ones() as f32 + rng.next() * 0.5;
                ka.total_cmp(&kb)
            });
        let Some(i) = open else {
            return Some(domains.iter().map(|d| Module(d.trailing_zeros() as u8)).collect());
        };
        let total: f32 = options(domains[i]).map(Module::weight).sum();
        let mut pick = rng.next() * total;
        let mut chosen = options(domains[i]).last().unwrap();
        for o in options(domains[i]) {
            pick -= o.weight();
            if pick <= 0.0 {
                chosen = o;
                break;
            }
        }
        domains[i] = 1 << chosen.0;
        if !propagate(block, heights, &mut domains, vec![i]) {
            return None;
        }
    }
}

/// Solves all cells, or with `previous = Some((modules, center))` only the cells near `center`; the
/// others keep their modules. The solved area grows until a solution exists.
pub fn solve(block: &Block, heights: &[u8], previous: Option<(&[Module], usize)>, seed: u64) -> Vec<Module> {
    let n = block.cells.len();
    let full: Vec<u64> = (0..n)
        .map(|i| (0..Module::COUNT).filter(|&k| allowed(block, heights, i, Module(k))).fold(0, |d, k| d | 1 << k))
        .collect();
    let radii: Vec<usize> = if previous.is_some() { (2..=n / 2 + 1).collect() } else { vec![n] };
    for radius in radii {
        for attempt in 0..12u64 {
            let mut rng = Lcg(seed.wrapping_mul(7919).wrapping_add(radius as u64 * 104729 + attempt));
            let domains: Vec<u64> = (0..n)
                .map(|i| match previous {
                    Some((modules, center)) if block.distance(i, center) > radius && full[i] & (1 << modules[i].0) != 0 => 1 << modules[i].0,
                    _ => full[i],
                })
                .collect();
            if let Some(modules) = solve_once(block, heights, domains, &mut rng) {
                return modules;
            }
        }
    }
    vec![Module::TABLE; n]
}

/// The models of one cell, in the cell's frame: x from -0.5 (left) to 0.5 (right), z from -0.5
/// (back) to 0.5 (front, the road). Baked `pieces` deform with the footprint; `props` stay rigid.
#[derive(Default)]
pub struct CellParts {
    pub pieces: Vec<(&'static str, Transform)>,
    pub props: Vec<(Pack, &'static str, Transform)>,
}

impl CellParts {
    fn add(&mut self, name: &'static str, transform: Transform) {
        self.pieces.push((name, transform));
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

fn seam_on(block: &Block, looks: &[Module], i: usize, side: usize) -> bool {
    match block.cells[i].edges[side] {
        Edge::Cell(n) if n == block.next(i) => looks[i].seam(),
        Edge::Cell(n) if n == block.prev(i) => looks[n].seam(),
        _ => false,
    }
}

pub fn parts(block: &Block, heights: &[u8], looks: &[Module], wfc: bool, i: usize) -> CellParts {
    let mut out = CellParts::default();
    let cell = &block.cells[i];
    let h = heights[i];
    if h == 0 {
        if cell.corner {
            out.add("tree", Transform::from_xyz(-0.1, 0.0, -0.1).with_scale(Vec3::splat(0.8)));
            out.props.push((Pack::Furniture, "bench", Transform::from_xyz(0.15, 0.0, 0.3).with_scale(Vec3::splat(Pack::Furniture.scale()))));
        }
        return out;
    }
    let look = if wfc { looks[i] } else { Module::TABLE };
    let window = if look.small_windows() { 2 } else { 1 };
    let upper = MATERIALS[look.material()];
    let ground = MATERIALS[0];

    for storey in 0..h as u32 {
        let names = if storey == 0 { ground } else { upper };
        for side in SIDES {
            let name = match cell.edges[side] {
                Edge::Road if storey == 0 && side == FRONT => "wall-door",
                Edge::Road | Edge::Court => names[window],
                Edge::Cell(n) if heights[n] as u32 <= storey => names[0],
                Edge::Cell(_) => continue,
            };
            out.wall(name, side, storey);
        }
    }

    let y = h as f32;
    let end = |side: usize| block.end(heights, i, side, wfc && seam_on(block, looks, i, side));
    let roof = block.roof(heights, i);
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
            let arm = dir(block.arm_side(i));
            let road = -arm;
            out.quarter("roof-high-corner", y, (road + Vec2::Y) * 0.25, Vec2::new(1.0, -1.0), arm + Vec2::NEG_Y);
            out.quarter("roof-high-cornerinner", y, (arm + Vec2::NEG_Y) * 0.25, Vec2::new(-1.0, 1.0), arm + Vec2::NEG_Y);
            out.slope(y, (arm + Vec2::Y) * 0.25, Vec2::Y, 0.5, 0.5, &[]);
            out.slope(y, (road + Vec2::NEG_Y) * 0.25, road, 0.5, 0.5, &[]);
        }
        Roof::None => {}
    }

    if look.chimney() && wfc {
        let at = match roof {
            Roof::AlongX => Vec2::new(0.25, 0.0),
            Roof::AlongZ => Vec2::new(0.0, -0.25),
            _ => Vec2::ZERO,
        };
        out.add("chimney", Transform::from_xyz(at.x, y + RIDGE - 0.45, at.y).with_scale(Vec3::splat(0.6)));
    }
    out
}
