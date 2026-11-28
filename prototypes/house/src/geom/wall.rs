use bevy::math::DVec2;

/// A timber-framed wall in the x (across) / y (up) plane, facing +z. Beams stand from z = 0 to their depth;
/// the plaster panels sit at z = inset, behind the front of the beams.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallSettings {
    pub width: f64,
    pub height: f64,
    pub sill: f64,
    pub plate: f64,
    pub post: f64,
    pub rail: f64,
    pub rail_y: f64,
    pub brace: f64,
    pub depth: f64,
    pub inset: f64,
}

impl Default for WallSettings {
    fn default() -> Self {
        WallSettings { width: 2.4, height: 2.4, sill: 0.26, plate: 0.22, post: 0.26, rail: 0.2, rail_y: 1.0, brace: 0.17, depth: 0.2, inset: 0.1 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WallBeam {
    pub a: DVec2,
    pub b: DVec2,
    pub width: f64,
    pub depth: f64,
    pub extend: f64,
}

pub struct Layout {
    pub beams: Vec<WallBeam>,
    pub panels: Vec<Vec<DVec2>>,
    pub settings: WallSettings,
}

pub fn rect(x0: f64, x1: f64, y0: f64, y1: f64) -> Vec<DVec2> {
    vec![DVec2::new(x0, y0), DVec2::new(x1, y0), DVec2::new(x1, y1), DVec2::new(x0, y1)]
}

/// The part of a convex polygon where f(p) >= 0, for a linear f.
pub fn clip(poly: &[DVec2], f: impl Fn(DVec2) -> f64) -> Vec<DVec2> {
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let (fa, fb) = (f(a), f(b));
        if fa >= 0.0 {
            out.push(a);
        }
        if (fa >= 0.0) != (fb >= 0.0) {
            out.push(a + (b - a) * (fa / (fa - fb)));
        }
    }
    out
}

pub fn area(poly: &[DVec2]) -> f64 {
    (0..poly.len()).map(|i| poly[i].perp_dot(poly[(i + 1) % poly.len()])).sum::<f64>() / 2.0
}

fn beam(a: DVec2, b: DVec2, width: f64, depth: f64, extend: f64) -> WallBeam {
    WallBeam { a, b, width, depth, extend }
}

fn split_by_brace(poly: &[DVec2], a: DVec2, b: DVec2, width: f64) -> [Vec<DVec2>; 2] {
    let d = b - a;
    let n = DVec2::new(-d.y, d.x) / d.length();
    let side = |p: DVec2| (p - a).dot(n);
    [clip(poly, |p| side(p) - width / 2.0), clip(poly, |p| -side(p) - width / 2.0)]
}

fn distinct(poly: &[DVec2]) -> Vec<DVec2> {
    (0..poly.len()).filter(|&i| poly[i].distance(poly[(i + 1) % poly.len()]) > 1e-7).map(|i| poly[i]).collect()
}

fn usable(polys: Vec<Vec<DVec2>>) -> Vec<Vec<DVec2>> {
    polys.iter().map(|p| distinct(p)).filter(|p| p.len() >= 3 && area(p) > 1e-6).collect()
}

/// `corners: false` leaves out the corner posts, for a wall that fits between two walls with corner posts.
pub fn layout(s: WallSettings, corners: bool) -> Layout {
    let hw = s.width / 2.0;
    let top = s.height - s.plate;
    let inner = if corners { hw - s.post } else { hw };
    let half = s.post / 2.0;
    let brace_a = DVec2::new(-inner, s.sill);
    let brace_b = DVec2::new(-half, s.rail_y);
    let rail_mid = s.rail_y + s.rail / 2.0;
    let v = DVec2::new;
    let mut beams = vec![beam(v(-hw, s.sill / 2.0), v(hw, s.sill / 2.0), s.sill, s.depth, 0.0), beam(v(-hw, top + s.plate / 2.0), v(hw, top + s.plate / 2.0), s.plate, s.depth, 0.0)];
    if corners {
        beams.push(beam(v(-hw + half, s.sill), v(-hw + half, top), s.post, s.depth, 0.0));
        beams.push(beam(v(hw - half, s.sill), v(hw - half, top), s.post, s.depth, 0.0));
    }
    beams.extend([
        beam(v(0.0, s.sill), v(0.0, top), s.post, s.depth, 0.0),
        beam(v(-inner, rail_mid), v(-half, rail_mid), s.rail, s.depth - 0.01, 0.0),
        beam(v(half, rail_mid), v(inner, rail_mid), s.rail, s.depth - 0.01, 0.0),
        beam(brace_a, brace_b, s.brace, s.depth - 0.02, 0.12),
    ]);
    let [lower_a, lower_b] = split_by_brace(&rect(-inner, -half, s.sill, s.rail_y), brace_a, brace_b, s.brace);
    let panels = usable(vec![
        lower_a,
        lower_b,
        rect(half, inner, s.sill, s.rail_y),
        rect(-inner, -half, s.rail_y + s.rail, top),
        rect(half, inner, s.rail_y + s.rail, top),
    ]);
    Layout { beams, panels, settings: s }
}

/// The gable triangle above a wall of width s.width (no corner posts), under roof slabs whose underside
/// passes through the outer wall top (house_width / 2, s.height) at this pitch. A king post stands under
/// the ridge beam, and 2 braces form a V. The plaster is cut into convex panels around them.
pub fn gable(s: WallSettings, house_width: f64, pitch: f64, ridge_width: f64) -> Layout {
    let hw = s.width / 2.0;
    let tan = pitch.tan();
    let under = |x: f64| s.height + (house_width / 2.0 - x.abs()) * tan;
    let king = ridge_width / 2.0;
    let apex = under(king);
    let v = DVec2::new;
    let poly = vec![v(-hw, s.height), v(hw, s.height), v(hw, under(hw)), v(king, apex), v(-king, apex), v(-hw, under(hw))];
    let mut beams = vec![beam(v(0.0, s.height), v(0.0, apex), ridge_width, s.depth - 0.02, 0.0)];
    let mut panels = Vec::new();
    for side in [-1.0, 1.0] {
        let xb = hw * 0.6;
        let a = v(side * king, s.height);
        let b = v(side * xb, under(xb) - 0.03);
        beams.push(beam(a, b, s.brace, s.depth - 0.03, 0.03));
        let half = clip(&poly, |p| side * p.x - king);
        panels.extend(split_by_brace(&half, a, b, s.brace));
    }
    Layout { beams, panels: usable(panels), settings: s }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EdgeKind {
    Bottom,
    Top,
    Side,
}

/// An edge of a convex, counterclockwise panel: the signed distance of p to it is
/// `(p - a) · inward`, positive inside the panel.
#[derive(Clone, Copy, Debug)]
pub struct PanelEdge {
    pub a: DVec2,
    pub inward: DVec2,
    pub kind: EdgeKind,
}

pub fn panel_edges(poly: &[DVec2]) -> Vec<PanelEdge> {
    (0..poly.len())
        .map(|i| {
            let a = poly[i];
            let e = poly[(i + 1) % poly.len()] - a;
            let inward = DVec2::new(-e.y, e.x) / e.length();
            let kind = if inward.y > 0.5 {
                EdgeKind::Bottom
            } else if inward.y < -0.5 {
                EdgeKind::Top
            } else {
                EdgeKind::Side
            };
            PanelEdge { a, inward, kind }
        })
        .collect()
}

/// The distance from p to each panel edge (up to 6), divided by a factor for the edge type: `bottom` for
/// edges below the panel, 1 for edges above it, `side` for the others. Unused slots are 100.
#[cfg(test)]
pub fn panel_distances(p: DVec2, edges: &[PanelEdge], bottom: f64, side: f64) -> [f64; 6] {
    let mut out = [100.0; 6];
    for (i, e) in edges.iter().take(6).enumerate() {
        let scale = match e.kind {
            EdgeKind::Bottom => bottom,
            EdgeKind::Top => 1.0,
            EdgeKind::Side => side,
        };
        out[i] = (p - e.a).dot(e.inward) / scale;
    }
    out
}
