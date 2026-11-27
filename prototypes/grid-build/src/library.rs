use std::path::Path;
use std::time::SystemTime;

use bevy::math::{Affine3A, EulerRot};
use bevy::prelude::*;
use serde::Deserialize;

pub const PATH: &str = "assets/library.ron";
const POLL_SECONDS: f32 = 0.5;

/// One Kenney model in the standard cell frame (see README). Rotation is in degrees, about Y, then X,
/// then Z.
#[derive(Deserialize, Clone, Debug)]
pub struct Part {
    pub model: String,
    #[serde(default)]
    pub position: (f32, f32, f32),
    #[serde(default)]
    pub rotation: (f32, f32, f32),
    #[serde(default = "one")]
    pub scale: (f32, f32, f32),
}

fn one() -> (f32, f32, f32) {
    (1.0, 1.0, 1.0)
}

impl Part {
    pub fn affine(&self) -> Affine3A {
        let (x, y, z) = self.rotation;
        let rotation = Quat::from_euler(EulerRot::YXZ, y.to_radians(), x.to_radians(), z.to_radians());
        Affine3A::from_scale_rotation_translation(self.scale.into(), rotation, self.position.into())
    }
}

#[derive(Deserialize, Clone, Default, Debug)]
#[serde(deny_unknown_fields)]
pub struct Library {
    #[serde(default)]
    pub wall_half: Vec<Part>,
    #[serde(default)]
    pub corner_outer: Vec<Part>,
    #[serde(default)]
    pub corner_inner: Vec<Part>,
    #[serde(default)]
    pub corner_diagonal: Vec<Part>,
    #[serde(default)]
    pub joint_straight: Vec<Part>,
    #[serde(default)]
    pub roof_slope: Vec<Part>,
    #[serde(default)]
    pub roof_gable: Vec<Part>,
    #[serde(default)]
    pub roof_hip: Vec<Part>,
    #[serde(default)]
    pub roof_valley: Vec<Part>,
    #[serde(default)]
    pub roof_flat: Vec<Part>,
    #[serde(default)]
    pub party_wall_half: Vec<Part>,
}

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
            Slot::JointStraight | Slot::RoofSlope => [true, true, false, false],
            Slot::RoofFlat => [true; 4],
            Slot::PartyWallHalf => [true, true, false, false],
        }
    }
}

impl Library {
    pub fn parts(&self, slot: Slot) -> &[Part] {
        match slot {
            Slot::WallHalf => &self.wall_half,
            Slot::CornerOuter => &self.corner_outer,
            Slot::CornerInner => &self.corner_inner,
            Slot::CornerDiagonal => &self.corner_diagonal,
            Slot::JointStraight => &self.joint_straight,
            Slot::RoofSlope => &self.roof_slope,
            Slot::RoofGable => &self.roof_gable,
            Slot::RoofHip => &self.roof_hip,
            Slot::RoofValley => &self.roof_valley,
            Slot::RoofFlat => &self.roof_flat,
            Slot::PartyWallHalf => &self.party_wall_half,
        }
    }

    fn parts_mut(&mut self) -> impl Iterator<Item = &mut Vec<Part>> {
        [
            &mut self.wall_half,
            &mut self.corner_outer,
            &mut self.corner_inner,
            &mut self.corner_diagonal,
            &mut self.joint_straight,
            &mut self.roof_slope,
            &mut self.roof_gable,
            &mut self.roof_hip,
            &mut self.roof_valley,
            &mut self.roof_flat,
            &mut self.party_wall_half,
        ]
        .into_iter()
    }

    pub fn models(&self) -> impl Iterator<Item = &str> {
        Slot::ALL.into_iter().flat_map(|s| self.parts(s).iter().map(|p| p.model.as_str()))
    }

    pub fn parse(text: &str) -> Result<Library, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// Removes parts whose model file does not exist, and returns their names.
    fn drop_missing(&mut self) -> Vec<String> {
        let mut missing = Vec::new();
        for parts in self.parts_mut() {
            parts.retain(|p| {
                let ok = Path::new("assets/town").join(format!("{}.glb", p.model)).exists();
                if !ok && !missing.contains(&p.model) {
                    missing.push(p.model.clone());
                }
                ok
            });
        }
        missing
    }
}

/// The library and the state of its file. `version` changes after each successful load.
#[derive(Resource, Default)]
pub struct Pieces {
    pub library: Library,
    pub version: u32,
    pub status: String,
    modified: Option<SystemTime>,
    since_poll: f32,
}

pub fn reload(time: Res<Time>, mut pieces: ResMut<Pieces>) {
    pieces.since_poll += time.delta_secs();
    if pieces.version > 0 && pieces.since_poll < POLL_SECONDS {
        return;
    }
    pieces.since_poll = 0.0;
    let modified = std::fs::metadata(PATH).and_then(|m| m.modified()).ok();
    if modified.is_none() {
        pieces.status = format!("{PATH} not found");
        return;
    }
    if modified == pieces.modified {
        return;
    }
    pieces.modified = modified;
    let text = match std::fs::read_to_string(PATH) {
        Ok(text) => text,
        Err(e) => {
            pieces.status = format!("{PATH}: {e}");
            return;
        }
    };
    match Library::parse(&text) {
        Ok(mut library) => {
            let missing = library.drop_missing();
            pieces.library = library;
            pieces.version += 1;
            pieces.status = if missing.is_empty() {
                format!("{PATH} loaded (version {})", pieces.version)
            } else {
                format!("{PATH} loaded, but these models do not exist in assets/town: {}", missing.join(", "))
            };
        }
        Err(e) => pieces.status = format!("{PATH} has an error, the old pieces stay: {e}"),
    }
}
