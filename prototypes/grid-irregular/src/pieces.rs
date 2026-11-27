use bevy::prelude::*;

use crate::mesh::MeshData;
use crate::params::Params;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    WallHalf,
    CornerOuter,
    CornerInner,
    CornerDiagonal,
    JointStraight,
    RoofSlope,
    RoofGable,
    RoofHip,
    RoofValley,
    RoofFlat,
    RoofStrip,
    RoofTerrace,
    PartyWallHalf,
}

impl Slot {
    pub const ALL: [Slot; 13] = [
        Slot::WallHalf,
        Slot::CornerOuter,
        Slot::CornerInner,
        Slot::CornerDiagonal,
        Slot::JointStraight,
        Slot::RoofSlope,
        Slot::RoofGable,
        Slot::RoofHip,
        Slot::RoofValley,
        Slot::RoofFlat,
        Slot::RoofStrip,
        Slot::RoofTerrace,
        Slot::PartyWallHalf,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Slot::WallHalf => "wall_half",
            Slot::CornerOuter => "corner_outer",
            Slot::CornerInner => "corner_inner",
            Slot::CornerDiagonal => "corner_diagonal",
            Slot::JointStraight => "joint_straight",
            Slot::RoofSlope => "roof_slope",
            Slot::RoofGable => "roof_gable",
            Slot::RoofHip => "roof_hip",
            Slot::RoofValley => "roof_valley",
            Slot::RoofFlat => "roof_flat",
            Slot::RoofStrip => "roof_strip",
            Slot::RoofTerrace => "roof_terrace",
            Slot::PartyWallHalf => "party_wall_half",
        }
    }

    /// The filled corners of the standard cell for this slot (c0 = -x-z, c1 = +x-z, c2 = +x+z, c3 = -x+z).
    pub fn filled(self) -> [bool; 4] {
        match self {
            Slot::WallHalf | Slot::CornerOuter | Slot::RoofGable | Slot::RoofHip => [true, false, false, false],
            Slot::CornerInner | Slot::RoofValley => [true, true, false, true],
            Slot::CornerDiagonal => [true, false, true, false],
            Slot::JointStraight | Slot::RoofSlope | Slot::PartyWallHalf => [true, true, false, false],
            Slot::RoofFlat | Slot::RoofStrip | Slot::RoofTerrace => [true; 4],
        }
    }
}

/// Which material a part of a piece gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Wall,
    Roof,
    Terrace,
    Party,
}

/// What a piece needs to know beyond its slot. Heights are above the wall top, in world units.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Detail {
    /// Roof quarters: the roof reaches past the x = 0 side (index 0) or the z = 0 side (index 1) of the
    /// quarter, because nothing is there.
    pub overhang: [bool; 2],
    /// Roof quarters: the roof height at the corner c0 (-0.5, -0.5), the middle of edge c0-c1
    /// (0, -0.5), the cell center (0, 0), and the middle of edge c0-c3 (-0.5, 0).
    pub heights: [f32; 4],
    /// Roof quarters: a flat terrace instead of a roof.
    pub terrace: bool,
    /// Walls: how far the wall continues above the wall top, at the middle of the cell edge (index 0)
    /// and at the cell center (index 1). Under a gable it follows the roof; on a terrace it is the
    /// parapet.
    pub fill: [f32; 2],
    /// Party walls: the height of the higher roof next to the wall, at the middle of the cell edge
    /// (index 0) and at the cell center (index 1).
    pub party: [f32; 2],
}

impl Detail {
    /// A typical detail for showing a slot alone.
    pub fn preview(slot: Slot, params: &Params) -> Detail {
        let r = params.roof_rise;
        let levels = |l: [f32; 4]| l.map(|x| x * r);
        match slot {
            Slot::RoofSlope => Detail { overhang: [false, true], heights: levels([1.0, 1.0, 0.0, 0.0]), ..default() },
            Slot::RoofGable => Detail { overhang: [true, true], heights: levels([1.0, 1.0, 0.0, 0.0]), ..default() },
            Slot::RoofHip => Detail { overhang: [true, true], heights: levels([1.0, 0.0, 0.0, 0.0]), ..default() },
            Slot::RoofValley => Detail { heights: levels([1.0, 1.0, 0.0, 1.0]), ..default() },
            Slot::RoofFlat => Detail { heights: levels([1.0; 4]), ..default() },
            Slot::RoofStrip => Detail { heights: levels([1.0, 2.0, 2.0, 1.0]), ..default() },
            Slot::RoofTerrace => Detail { terrace: true, ..default() },
            Slot::WallHalf => Detail { fill: [r, 0.0], ..default() },
            Slot::PartyWallHalf => Detail { party: [r, 0.0], ..default() },
            _ => Detail::default(),
        }
    }
}

fn xz(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// The pieces of a slot in the standard cell: x and z from -0.5 to 0.5, y up, walls from y = 0 to
/// `wall_height`. See README for the standard situation of each slot.
pub fn piece(slot: Slot, detail: Detail, params: &Params) -> Vec<(Part, MeshData)> {
    let h = params.wall_height;
    let t = params.wall_thickness;
    match slot {
        Slot::WallHalf => {
            let mut m = MeshData::default();
            let up = Vec3::Y * h;
            m.panels(Vec3::new(0.0, 0.0, -0.5), Vec3::Z * 0.5, up, params.panel_width);
            m.panels(Vec3::new(-t, 0.0, 0.0), Vec3::NEG_Z * 0.5, up, params.panel_width);
            let [f0, f1] = detail.fill;
            let top = [Vec3::new(0.0, h + f0, -0.5), Vec3::new(-t, h + f0, -0.5), Vec3::new(-t, h + f1, 0.0), Vec3::new(0.0, h + f1, 0.0)];
            m.quad(top, top.map(xz));
            if f0 > 0.0 || f1 > 0.0 {
                for x in [0.0, -t] {
                    let p = [Vec3::new(x, h, -0.5), Vec3::new(x, h, 0.0), Vec3::new(x, h + f1, 0.0), Vec3::new(x, h + f0, -0.5)];
                    m.quad(p, p.map(|q| Vec2::new(q.z, q.y)));
                }
            }
            vec![(Part::Wall, m)]
        }
        Slot::CornerInner => {
            let mut m = MeshData::default();
            let top = [Vec3::new(0.0, h, -t), Vec3::new(-t, h, -t), Vec3::new(-t, h, 0.0), Vec3::new(0.0, h, 0.0)];
            m.quad(top, top.map(xz));
            vec![(Part::Wall, m)]
        }
        Slot::CornerOuter | Slot::CornerDiagonal | Slot::JointStraight => Vec::new(),
        Slot::RoofSlope | Slot::RoofGable | Slot::RoofHip | Slot::RoofValley | Slot::RoofFlat | Slot::RoofStrip => {
            vec![(Part::Roof, roof_quarter(detail, params))]
        }
        Slot::RoofTerrace => vec![(Part::Terrace, roof_quarter(detail, params))],
        Slot::PartyWallHalf => vec![(Part::Party, party_wall(detail, params))],
    }
}

/// The height function of the plane through three points, over x and z.
fn plane(a: Vec3, b: Vec3, c: Vec3) -> impl Fn(f32, f32) -> f32 {
    let n = (b - a).cross(c - a);
    move |x: f32, z: f32| a.y - (n.x * (x - a.x) + n.z * (z - a.z)) / n.y
}

/// The quarter of c0 (x and z from -0.5 to 0), from its 4 heights. The two triangles meet on the
/// diagonal through c0, where hips and valleys fold. On open sides, the roof continues past the wall
/// by `roof_overhang` along the same planes, with an edge strip.
fn roof_quarter(detail: Detail, params: &Params) -> MeshData {
    let h = params.wall_height + if detail.terrace { 0.01 } else { 0.0 };
    let o = params.roof_overhang;
    let eu = if detail.overhang[0] { o } else { 0.0 };
    let ev = if detail.overhang[1] { o } else { 0.0 };
    let [h0, h1, h2, h3] = detail.heights;
    let corner = Vec3::new(-0.5, h0, -0.5);
    let first = plane(corner, Vec3::new(0.0, h1, -0.5), Vec3::new(0.0, h2, 0.0));
    let second = plane(corner, Vec3::new(0.0, h2, 0.0), Vec3::new(-0.5, h3, 0.0));
    let a = Vec3::new(-0.5, h + h0, -0.5);
    let b = Vec3::new(eu, h + first(eu, -0.5), -0.5);
    let c = Vec3::new(eu, h + (first(eu, ev) + second(eu, ev)) * 0.5, ev);
    let d = Vec3::new(-0.5, h + second(-0.5, ev), ev);
    let mut m = MeshData::default();
    m.tri([a, b, c], [a, b, c].map(xz));
    m.tri([a, c, d], [a, c, d].map(xz));
    let down = Vec3::NEG_Y * params.roof_thickness;
    let mut edge = |p: Vec3, q: Vec3| {
        m.quad([p, q, q + down, p + down], [Vec2::ZERO, Vec2::new(p.distance(q), 0.0), Vec2::new(p.distance(q), params.roof_thickness), Vec2::new(0.0, params.roof_thickness)]);
    };
    if eu > 0.0 {
        edge(b, c);
    }
    if ev > 0.0 {
        edge(c, d);
    }
    m
}

/// A party wall on the line x = 0 from the middle of edge c0-c1 (z = -0.5) to the cell center. Its top
/// follows the higher roof next to it, plus `party_rise`.
fn party_wall(detail: Detail, params: &Params) -> MeshData {
    let a = params.party_thickness * 0.5;
    let top = |f: f32| params.wall_height + f + params.party_rise;
    let (ym, yc) = (top(detail.party[0]), top(detail.party[1]));
    let mut m = MeshData::default();
    for side in [a, -a] {
        let p = [Vec3::new(side, 0.0, -0.5), Vec3::new(side, 0.0, 0.0), Vec3::new(side, yc, 0.0), Vec3::new(side, ym, -0.5)];
        m.quad(p, p.map(|q| Vec2::new(q.z, q.y)));
    }
    let lid = [Vec3::new(a, ym, -0.5), Vec3::new(a, yc, 0.0), Vec3::new(-a, yc, 0.0), Vec3::new(-a, ym, -0.5)];
    m.quad(lid, lid.map(xz));
    let end = [Vec3::new(a, 0.0, 0.0), Vec3::new(-a, 0.0, 0.0), Vec3::new(-a, yc, 0.0), Vec3::new(a, yc, 0.0)];
    m.quad(end, end.map(|q| Vec2::new(q.x, q.y)));
    m
}
