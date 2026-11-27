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
    PartyWallHalf,
}

impl Slot {
    pub const ALL: [Slot; 11] = [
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
            Slot::RoofFlat => [true; 4],
        }
    }
}

/// Which material a part of a piece gets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Wall,
    Roof,
    Party,
}

/// What a piece needs to know beyond its slot.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Detail {
    /// Roofs: the roof reaches past the x = 0 side (index 0) or the z = 0 side (index 1) of the quarter,
    /// because nothing is there.
    pub overhang: [bool; 2],
    /// Party walls: the roof height next to the wall, as a part of the rise (0 = eave, 1 = ridge), at the
    /// middle of the cell edge (index 0) and at the cell center (index 1).
    pub party: [f32; 2],
}

impl Detail {
    /// A typical detail for showing a slot alone.
    pub fn preview(slot: Slot) -> Detail {
        match slot {
            Slot::RoofSlope => Detail { overhang: [false, true], ..default() },
            Slot::RoofGable | Slot::RoofHip => Detail { overhang: [true, true], ..default() },
            Slot::PartyWallHalf => Detail { party: [1.0, 0.0], ..default() },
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
            let top = [Vec3::new(0.0, h, -0.5), Vec3::new(-t, h, -0.5), Vec3::new(-t, h, 0.0), Vec3::new(0.0, h, 0.0)];
            m.quad(top, top.map(xz));
            vec![(Part::Wall, m)]
        }
        Slot::CornerInner => {
            let mut m = MeshData::default();
            let top = [Vec3::new(0.0, h, -t), Vec3::new(-t, h, -t), Vec3::new(-t, h, 0.0), Vec3::new(0.0, h, 0.0)];
            m.quad(top, top.map(xz));
            vec![(Part::Wall, m)]
        }
        Slot::CornerOuter | Slot::CornerDiagonal | Slot::JointStraight => Vec::new(),
        Slot::RoofSlope | Slot::RoofGable | Slot::RoofHip | Slot::RoofValley | Slot::RoofFlat => {
            let mut parts = vec![(Part::Roof, roof_quarter(slot, detail, params))];
            if slot == Slot::RoofGable {
                let mut m = MeshData::default();
                let p = [Vec3::new(0.0, h, 0.0), Vec3::new(0.0, h, -0.5), Vec3::new(0.0, h + params.roof_rise, -0.5)];
                m.tri(p, p.map(|q| Vec2::new(q.z, q.y)));
                parts.push((Part::Wall, m));
            }
            parts
        }
        Slot::PartyWallHalf => vec![(Part::Party, party_wall(detail, params))],
    }
}

/// The rise of a roof quarter at (x, z), as a part of `roof_rise`: 1 on a ridge, 0 on an eave line, and
/// below 0 on an overhang.
pub fn rise(slot: Slot, x: f32, z: f32) -> f32 {
    match slot {
        Slot::RoofSlope | Slot::RoofGable => -2.0 * z,
        Slot::RoofHip => 2.0 * (-x).min(-z),
        Slot::RoofValley => 2.0 * (-x).max(-z),
        _ => 1.0,
    }
}

/// The quarter of c0 (x and z from -0.5 to 0), extended by the overhang on the open sides. Ridges lie
/// on the grid lines z = -0.5 (slope, gable) or on both lines (valley, flat). The two triangles meet on
/// the diagonal through c0, where hips and valleys fold.
fn roof_quarter(slot: Slot, detail: Detail, params: &Params) -> MeshData {
    let (h, r, o) = (params.wall_height, params.roof_rise, params.roof_overhang);
    let eu = if detail.overhang[0] { o } else { 0.0 };
    let ev = if detail.overhang[1] { o } else { 0.0 };
    let at = |x: f32, z: f32| Vec3::new(x, h + r * rise(slot, x, z), z);
    let (a, b, c, d) = (at(-0.5, -0.5), at(eu, -0.5), at(eu, ev), at(-0.5, ev));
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
    let top = |f: f32| params.wall_height + params.roof_rise * f + params.party_rise;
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
