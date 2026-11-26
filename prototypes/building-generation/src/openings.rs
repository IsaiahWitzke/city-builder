use std::f32::consts::PI;

use bevy::math::{Affine3A, Quat, Vec2, Vec3};

use crate::obj::Piece;

/// A rectangular hole in a wall piece. `depth` is the signed Z of the recessed back face.
#[derive(Clone, Copy, Debug)]
pub struct Opening {
    pub min: Vec2,
    pub max: Vec2,
    pub depth: f32,
}

pub fn find(piece: &Piece) -> Vec<Opening> {
    let mut openings: Vec<Opening> = Vec::new();
    for tri in &piece.triangles {
        let p = tri.map(|(v, _)| piece.positions[v]);
        let z = p[0].z;
        if p.iter().any(|q| (q.z - z).abs() > 1e-4) || !(0.3..0.499).contains(&z.abs()) {
            continue;
        }
        let min = p.iter().fold(Vec2::splat(f32::MAX), |m, q| m.min(Vec2::new(q.x, q.y)));
        let max = p.iter().fold(Vec2::splat(f32::MIN), |m, q| m.max(Vec2::new(q.x, q.y)));
        let overlapping = openings.iter_mut().find(|o| {
            (o.depth - z).abs() < 1e-4 && min.x < o.max.x - 1e-4 && max.x > o.min.x + 1e-4
        });
        match overlapping {
            Some(o) => {
                o.min = o.min.min(min);
                o.max = o.max.max(max);
            }
            None => openings.push(Opening { min, max, depth: z }),
        }
    }
    openings
}

/// Kenney door and window models: name, width, height. Origin at the bottom center of the back.
const FILLERS: [(&str, f32, f32); 6] = [
    ("door-brown", 0.25, 0.5),
    ("window-brown", 0.3125, 0.38),
    ("window-brown-narrow", 0.1875, 0.422),
    ("window-brown-wide", 0.75, 0.38),
    ("window-brown-large", 0.375, 0.5),
    ("window-brown-tall", 0.3125, 0.5),
];

/// The door or window model that fits the opening best, and the transform that fits it exactly.
pub fn filler(opening: &Opening) -> (&'static str, Affine3A) {
    let size = opening.max - opening.min;
    let is_door = opening.min.y < 0.01;
    let (name, w, h) = FILLERS
        .iter()
        .filter(|(name, _, _)| name.starts_with("door") == is_door)
        .min_by(|a, b| {
            let cost = |f: &(&str, f32, f32)| (f.1 - size.x).abs() + (f.2 - size.y).abs();
            cost(a).total_cmp(&cost(b))
        })
        .copied()
        .unwrap();
    let rotation = if opening.depth < 0.0 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY };
    let translation = Vec3::new((opening.min.x + opening.max.x) * 0.5, opening.min.y, opening.depth);
    let transform = Affine3A::from_scale_rotation_translation(
        Vec3::new(size.x / w, size.y / h, 1.0),
        rotation,
        translation,
    );
    (name, transform)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::obj::Library;

    fn names(piece: &str) -> Vec<&'static str> {
        let mut lib = Library::new(crate::obj::MODULAR);
        let mut openings = find(lib.get(piece));
        openings.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
        openings.iter().map(|o| filler(o).0).collect()
    }

    #[test]
    fn finds_openings_and_fillers() {
        assert_eq!(names("building-window"), ["window-brown"]);
        assert_eq!(names("building-door"), ["door-brown"]);
        assert_eq!(names("building-windows"), ["window-brown", "window-brown"]);
        assert_eq!(names("building-window-wide"), ["window-brown-wide"]);
        assert_eq!(names("building-window-door-window"), ["window-brown-narrow", "door-brown", "window-brown-narrow"]);
        assert_eq!(names("building-block").len(), 0);
    }
}
