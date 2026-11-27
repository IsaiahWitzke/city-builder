use std::time::SystemTime;

use bevy::prelude::*;
use serde::Deserialize;

pub const PATH: &str = "assets/params.ron";
const POLL_SECONDS: f32 = 0.5;

/// Sizes and colors of the generated pieces. 1 unit = 1 storey = 1 grid cell.
#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Params {
    pub wall_height: f32,
    pub wall_thickness: f32,
    /// Width of one wall panel. A wall face is divided into panels, so details can go into them later.
    pub panel_width: f32,
    /// Height of the ridge above the top of the walls.
    pub roof_rise: f32,
    /// How far the roof reaches past an outside wall.
    pub roof_overhang: f32,
    /// Height of the roof edge strip under an overhang.
    pub roof_thickness: f32,
    /// How far a party wall stands above the roofs next to it.
    pub party_rise: f32,
    pub party_thickness: f32,
    /// Height of the parapet around a flat terrace roof.
    pub terrace_parapet: f32,
    /// Wall colors for each type: house, grain mill, bakery, sawmill, furniture workshop.
    pub wall_colors: Vec<String>,
    /// Roof colors for each family.
    pub roof_colors: Vec<String>,
    pub party_color: String,
    pub terrace_color: String,
}

impl Default for Params {
    fn default() -> Self {
        Params::parse(include_str!("../assets/params.ron")).expect("assets/params.ron")
    }
}

impl Params {
    pub fn parse(text: &str) -> Result<Params, String> {
        let params: Params = ron::from_str(text).map_err(|e| e.to_string())?;
        for hex in params.wall_colors.iter().chain(&params.roof_colors).chain([&params.party_color, &params.terrace_color]) {
            Srgba::hex(hex).map_err(|_| format!("{hex} is not a color"))?;
        }
        if params.panel_width <= 0.0 {
            return Err("panel_width must be more than 0".into());
        }
        if params.wall_colors.is_empty() || params.roof_colors.is_empty() {
            return Err("wall_colors and roof_colors need at least one color".into());
        }
        Ok(params)
    }
}

/// The parameters and the state of their file. `version` changes after each successful load.
#[derive(Resource)]
pub struct Tuning {
    pub params: Params,
    pub version: u32,
    pub status: String,
    modified: Option<SystemTime>,
    since_poll: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        Tuning { params: Params::default(), version: 1, status: String::new(), modified: None, since_poll: POLL_SECONDS }
    }
}

pub fn reload(time: Res<Time>, mut tuning: ResMut<Tuning>) {
    tuning.since_poll += time.delta_secs();
    if tuning.since_poll < POLL_SECONDS {
        return;
    }
    tuning.since_poll = 0.0;
    let modified = std::fs::metadata(PATH).and_then(|m| m.modified()).ok();
    if modified.is_none() || modified == tuning.modified {
        return;
    }
    let first = tuning.modified.is_none();
    tuning.modified = modified;
    let result = std::fs::read_to_string(PATH).map_err(|e| e.to_string()).and_then(|text| Params::parse(&text));
    match result {
        Ok(params) => {
            tuning.params = params;
            if !first {
                tuning.version += 1;
            }
            tuning.status = format!("{PATH} loaded (version {})", tuning.version);
        }
        Err(e) => tuning.status = format!("{PATH} has an error, the old values stay: {e}"),
    }
}
