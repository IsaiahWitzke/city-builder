use std::collections::HashMap;
use std::path::PathBuf;

use bevy::math::{Vec2, Vec3};

pub struct Piece {
    pub positions: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub triangles: Vec<[(usize, usize); 3]>,
    /// Index into `materials` for each triangle.
    pub triangle_materials: Vec<usize>,
    pub materials: Vec<String>,
}

pub fn parse(src: &str) -> Piece {
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut triangles = Vec::new();
    let mut triangle_materials = Vec::new();
    let mut materials: Vec<String> = Vec::new();
    let mut current = 0;
    for line in src.lines() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let v: Vec<f32> = parts.take(3).map(|p| p.parse().unwrap()).collect();
                positions.push(Vec3::new(v[0], v[1], v[2]));
            }
            Some("vt") => {
                let v: Vec<f32> = parts.take(2).map(|p| p.parse().unwrap()).collect();
                uvs.push(Vec2::new(v[0], 1.0 - v[1]));
            }
            Some("usemtl") => {
                let name = parts.next().unwrap_or("default").to_string();
                current = materials.iter().position(|m| *m == name).unwrap_or_else(|| {
                    materials.push(name);
                    materials.len() - 1
                });
            }
            Some("f") => {
                if materials.is_empty() {
                    materials.push("default".to_string());
                }
                let corners: Vec<(usize, usize)> = parts
                    .map(|c| {
                        let mut idx = c.split('/').map(|i| i.parse::<usize>().unwrap() - 1);
                        (idx.next().unwrap(), idx.next().unwrap())
                    })
                    .collect();
                for i in 1..corners.len() - 1 {
                    triangles.push([corners[0], corners[i], corners[i + 1]]);
                    triangle_materials.push(current);
                }
            }
            _ => {}
        }
    }
    Piece { positions, uvs, triangles, triangle_materials, materials }
}

/// Material name -> texture file name, from all `.mtl` files in a folder.
pub fn material_textures(dir: &str) -> HashMap<String, String> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets").join(dir);
    let mut map = HashMap::new();
    for entry in std::fs::read_dir(&dir).unwrap().flatten() {
        if entry.path().extension().is_none_or(|e| e != "mtl") {
            continue;
        }
        let src = std::fs::read_to_string(entry.path()).unwrap();
        let mut name = None;
        for line in src.lines().map(str::trim) {
            if let Some(n) = line.strip_prefix("newmtl ") {
                name = Some(n.trim().to_string());
            } else if let (Some(texture), Some(n)) = (line.strip_prefix("map_Kd "), &name) {
                let file = texture.trim().rsplit(['/', '\\']).next().unwrap().to_string();
                map.insert(n.clone(), file);
            }
        }
    }
    map
}

pub struct Library {
    dir: &'static str,
    pieces: HashMap<String, Piece>,
}

impl Library {
    /// `dir` is the folder of `.obj` files, relative to `assets/`.
    pub fn new(dir: &'static str) -> Self {
        Library { dir, pieces: HashMap::new() }
    }

    pub fn get(&mut self, name: &str) -> &Piece {
        let dir = self.dir;
        self.pieces.entry(name.to_string()).or_insert_with(|| {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(dir)
                .join(format!("{name}.obj"));
            let src = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            parse(&src)
        })
    }
}

pub const MODULAR: &str = "kenney/obj";
pub const FANTASY: &str = "kenney-fantasy/obj";
