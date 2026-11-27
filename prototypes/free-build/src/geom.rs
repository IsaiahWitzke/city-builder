use bevy::prelude::*;

pub fn point_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * t)
}

/// The parameters (t on `a`–`b`, u on `c`–`d`) where the two segments cross, if they do.
pub fn crossing(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<(f32, f32)> {
    let r = b - a;
    let s = d - c;
    let denom = r.perp_dot(s);
    if denom.abs() < 1e-9 {
        return None;
    }
    let t = (c - a).perp_dot(s) / denom;
    let u = (c - a).perp_dot(r) / denom;
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then_some((t, u))
}

pub fn segment_segment(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f32 {
    if crossing(a, b, c, d).is_some() {
        return 0.0;
    }
    point_segment(a, c, d).min(point_segment(b, c, d)).min(point_segment(c, a, b)).min(point_segment(d, a, b))
}

pub fn inside(poly: &[Vec2], p: Vec2) -> bool {
    let n = poly.len();
    let sides: Vec<f32> = (0..n).map(|k| (poly[(k + 1) % n] - poly[k]).perp_dot(p - poly[k])).collect();
    sides.iter().all(|&s| s >= 0.0) || sides.iter().all(|&s| s <= 0.0)
}

pub fn area(poly: &[Vec2]) -> f32 {
    let n = poly.len();
    (0..n).map(|k| poly[k].perp_dot(poly[(k + 1) % n])).sum::<f32>().abs() * 0.5
}

pub fn centroid(poly: &[Vec2]) -> Vec2 {
    poly.iter().copied().sum::<Vec2>() / poly.len() as f32
}

fn edges(poly: &[Vec2]) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
    (0..poly.len()).map(move |k| (poly[k], poly[(k + 1) % poly.len()]))
}

/// 0 when the convex polygons touch or overlap.
pub fn poly_poly(a: &[Vec2], b: &[Vec2]) -> f32 {
    if a.iter().any(|&p| inside(b, p)) || b.iter().any(|&p| inside(a, p)) {
        return 0.0;
    }
    edges(a).flat_map(|(p, q)| edges(b).map(move |(r, s)| segment_segment(p, q, r, s))).fold(f32::INFINITY, f32::min)
}

/// 0 when the polyline enters the convex polygon.
pub fn poly_polyline(poly: &[Vec2], line: &[Vec2]) -> f32 {
    if line.iter().any(|&p| inside(poly, p)) {
        return 0.0;
    }
    line.windows(2)
        .flat_map(|w| edges(poly).map(move |(r, s)| segment_segment(w[0], w[1], r, s)))
        .fold(f32::INFINITY, f32::min)
}

/// `poly` moved toward its centroid by `by`, so that polygons that only share a side do not overlap.
pub fn shrink(poly: &[Vec2], by: f32) -> Vec<Vec2> {
    let c = centroid(poly);
    poly.iter().map(|&p| p + (c - p).normalize_or_zero() * by).collect()
}
