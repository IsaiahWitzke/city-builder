use bevy::prelude::*;

use crate::geom;
use crate::roads::{Network, HALF};
use crate::units::{corners, outward, Town, BACK, FRONT, SAME, SIDES};

/// A road center line within this distance (plus the half width) pulls the front of a unit onto it.
const ROAD_SNAP: f32 = 1.5;
/// A free side of a house within this distance gives its corners to the preview.
const NEIGHBOR_SNAP: f32 = 0.35;
/// The cursor within this distance of the middle of the space next to a free side attaches there.
const ATTACH: f32 = 0.6;
/// Two units that do not share a wall stay this far apart (1.5 m).
const MIN_GAP: f32 = 0.5;
const MIN_ANGLE: f32 = 60.0;
const MAX_ANGLE: f32 = 120.0;
const MIN_AREA: f32 = 0.6;
const MAX_AREA: f32 = 1.5;

pub struct Preview {
    pub quad: [Vec2; 4],
    pub problem: Option<&'static str>,
    pub road: bool,
    pub walls: usize,
}

/// The road edge on one side of a road, as a polyline with the arc length at each point, and the
/// direction from the road to that side at each point.
struct RoadSide {
    points: Vec<Vec2>,
    away: Vec<Vec2>,
    lengths: Vec<f32>,
}

impl RoadSide {
    fn new(curve: &[Vec2], sign: f32) -> Self {
        let n = curve.len();
        let away: Vec<Vec2> = (0..n)
            .map(|k| {
                let t = (curve[(k + 1).min(n - 1)] - curve[k.saturating_sub(1)]).normalize_or(Vec2::X);
                Vec2::new(-t.y, t.x) * sign
            })
            .collect();
        let points: Vec<Vec2> = (0..n).map(|k| curve[k] + away[k] * HALF).collect();
        let mut lengths = vec![0.0];
        for k in 1..n {
            lengths.push(lengths[k - 1] + points[k].distance(points[k - 1]));
        }
        RoadSide { points, away, lengths }
    }

    fn total(&self) -> f32 {
        *self.lengths.last().unwrap()
    }

    fn arc_of(&self, p: Vec2) -> f32 {
        let mut best = (f32::INFINITY, 0.0);
        for k in 0..self.points.len() - 1 {
            let (a, b) = (self.points[k], self.points[k + 1]);
            let ab = b - a;
            let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
            let d = p.distance(a + ab * t);
            if d < best.0 {
                best = (d, self.lengths[k] + (self.lengths[k + 1] - self.lengths[k]) * t);
            }
        }
        best.1
    }

    /// The road edge point at arc length `s`, and the direction away from the road there.
    fn at(&self, s: f32) -> (Vec2, Vec2) {
        let s = s.clamp(0.0, self.total());
        let k = self.lengths.partition_point(|&l| l < s).clamp(1, self.points.len() - 1);
        let (a, b) = (self.lengths[k - 1], self.lengths[k]);
        let t = if b > a { (s - a) / (b - a) } else { 0.0 };
        (self.points[k - 1].lerp(self.points[k], t), self.away[k - 1].lerp(self.away[k], t).normalize_or(Vec2::Y))
    }
}

/// Back-left, back-right, front-right, front-left from the front and right directions.
pub fn square(center: Vec2, front: Vec2) -> [Vec2; 4] {
    let right = Vec2::new(front.y, -front.x);
    let (f, r) = (front * 0.5, right * 0.5);
    [center - f - r, center - f + r, center + f + r, center + f - r]
}

/// Puts the front on the nearest road edge, following the curve. A lateral side that comes near a
/// house on the same road takes that house's corners, and the unit continues 1 unit along the road.
fn on_road(p: Vec2, town: &Town, roads: &Network) -> Option<[Vec2; 4]> {
    let hit = roads.nearest_edge(p)?;
    if hit.distance > HALF + ROAD_SNAP {
        return None;
    }
    let curve = &roads.edge(hit.edge).curve;
    let tangent = curve[hit.segment + 1] - curve[hit.segment];
    let sign = if tangent.perp_dot(p - hit.point) >= 0.0 { 1.0 } else { -1.0 };
    let side = RoadSide::new(curve, sign);
    if side.total() < 1.0 {
        return None;
    }
    let s = side.arc_of(p).clamp(0.5, side.total() - 0.5);
    let (mid, away) = side.at(s);
    let right = Vec2::new(-away.y, away.x);
    let toward_right = if (side.at(s + 0.1).0 - mid).dot(right) >= 0.0 { 1.0 } else { -1.0 };
    let corner = |s: f32| {
        let (front, away) = side.at(s);
        (front + away, front)
    };
    let (bl, fl) = corner(s - 0.5 * toward_right);
    let (br, fr) = corner(s + 0.5 * toward_right);
    let mut quad = [bl, br, fr, fl];

    let mut best: Option<(f32, [Vec2; 4])> = None;
    for (_, _, a, b) in town.free_sides() {
        for (front_corner, back_corner, direction) in [(3, 0, 1.0), (2, 1, -1.0)] {
            let (front, back) = if a.distance(quad[front_corner]) + b.distance(quad[back_corner]) <= b.distance(quad[front_corner]) + a.distance(quad[back_corner]) { (a, b) } else { (b, a) };
            let error = front.distance(quad[front_corner]).max(back.distance(quad[back_corner]));
            if error > NEIGHBOR_SNAP || best.is_some_and(|(e, _)| e <= error) {
                continue;
            }
            let (other_back, other_front) = corner(side.arc_of(front) + direction * toward_right);
            let mut snapped = quad;
            snapped[front_corner] = front;
            snapped[back_corner] = back;
            let (oc_front, oc_back) = if front_corner == 3 { (2, 1) } else { (3, 0) };
            snapped[oc_front] = other_front;
            snapped[oc_back] = other_back;
            best = Some((error, snapped));
        }
    }
    if let Some((_, snapped)) = best {
        quad = snapped;
    }
    Some(quad)
}

/// Away from roads: next to the nearest free side of a house, or a free square turned by `angle`.
fn free(p: Vec2, angle: f32, town: &Town) -> [Vec2; 4] {
    let front = Vec2::new(angle.sin(), angle.cos());
    let mut quad = square(p, front);
    let slot = town
        .free_sides()
        .map(|(i, s, a, b)| (a, b, outward(&town.unit(i).quad, s)))
        .map(|(a, b, out)| ((a + b) * 0.5 + out * 0.5, a, b, out))
        .filter(|(center, ..)| center.distance(p) <= ATTACH)
        .min_by(|x, y| x.0.distance(p).total_cmp(&y.0.distance(p)));
    let Some((center, a, b, out)) = slot else { return quad };
    quad = square(center, front);
    let side = SIDES.into_iter().min_by(|&x, &y| outward(&quad, x).dot(out).total_cmp(&outward(&quad, y).dot(out))).unwrap();
    let [c0, c1] = corners(side);
    let (p0, p1) = if a.distance(quad[c0]) + b.distance(quad[c1]) <= b.distance(quad[c0]) + a.distance(quad[c1]) { (a, b) } else { (b, a) };
    let across = |c: usize| match side {
        FRONT | BACK => [3, 2, 1, 0][c],
        _ => [1, 0, 3, 2][c],
    };
    quad[c0] = p0;
    quad[c1] = p1;
    quad[across(c0)] = p0 + out;
    quad[across(c1)] = p1 + out;
    quad
}

/// Sides of the preview that match a free side of a house take its corners exactly. A corner that
/// another match already set must agree.
fn close_gaps(quad: &mut [Vec2; 4], town: &Town) -> usize {
    let mut fixed = [false; 4];
    let mut walls = 0;
    for side in SIDES {
        let [c0, c1] = corners(side);
        let found = town.free_sides().find_map(|(_, _, a, b)| {
            let (p0, p1) = if a.distance(quad[c0]) + b.distance(quad[c1]) <= b.distance(quad[c0]) + a.distance(quad[c1]) { (a, b) } else { (b, a) };
            let close = p0.distance(quad[c0]) <= NEIGHBOR_SNAP && p1.distance(quad[c1]) <= NEIGHBOR_SNAP;
            let agrees = (!fixed[c0] || p0.distance(quad[c0]) < SAME) && (!fixed[c1] || p1.distance(quad[c1]) < SAME);
            (close && agrees).then_some((p0, p1))
        });
        if let Some((p0, p1)) = found {
            quad[c0] = p0;
            quad[c1] = p1;
            fixed[c0] = true;
            fixed[c1] = true;
            walls += 1;
        }
    }
    walls
}

fn problem(quad: &[Vec2; 4], town: &Town, roads: &Network) -> Option<&'static str> {
    let turns: Vec<f32> = (0..4).map(|k| (quad[(k + 1) % 4] - quad[k]).perp_dot(quad[(k + 2) % 4] - quad[(k + 1) % 4])).collect();
    if !(turns.iter().all(|&t| t > 0.0) || turns.iter().all(|&t| t < 0.0)) {
        return Some("the shape is not convex");
    }
    for k in 0..4 {
        let (a, b) = (quad[(k + 3) % 4] - quad[k], quad[(k + 1) % 4] - quad[k]);
        let degrees = a.angle_to(b).abs().to_degrees();
        if !(MIN_ANGLE..=MAX_ANGLE).contains(&degrees) {
            return Some("a corner angle is outside 60-120 degrees");
        }
    }
    let area = geom::area(quad);
    if area < MIN_AREA {
        return Some("the area is too small");
    }
    if area > MAX_AREA {
        return Some("the area is too large");
    }
    if !roads.clear_of(quad, None) {
        return Some("it is on a road");
    }
    let shrunk = geom::shrink(quad, 0.03);
    for i in town.ids() {
        let other = town.unit(i).quad;
        if geom::poly_poly(&shrunk, &geom::shrink(&other, 0.03)) == 0.0 {
            return Some("it overlaps a house");
        }
        let touches = quad.iter().any(|p| other.iter().any(|q| p.distance(*q) < SAME));
        if !touches && geom::poly_poly(quad, &other) < MIN_GAP {
            return Some("it is less than 1.5 m from a house without a shared wall");
        }
    }
    None
}

fn finish(mut quad: [Vec2; 4], road: bool, town: &Town, roads: &Network) -> Preview {
    let walls = close_gaps(&mut quad, town);
    Preview { quad, problem: problem(&quad, town, roads), road, walls }
}

/// The road placement when it is valid, else the free placement when it is valid (for example behind
/// a row of houses near a road), else the road placement with its problem.
pub fn preview(p: Vec2, angle: f32, town: &Town, roads: &Network) -> Preview {
    let on_road = on_road(p, town, roads).map(|quad| finish(quad, true, town, roads));
    if let Some(preview) = &on_road
        && preview.problem.is_none() {
            return on_road.unwrap();
        }
    let free = finish(free(p, angle, town), false, town, roads);
    match on_road {
        Some(preview) if free.problem.is_some() => preview,
        _ => free,
    }
}
