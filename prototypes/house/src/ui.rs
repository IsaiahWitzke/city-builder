use std::ops::RangeInclusive;

use bevy::prelude::*;
use bevy::window::RequestRedraw;
use bevy_egui::{EguiContexts, egui};

use crate::Args;
use crate::geom::beam::NormalMode;
use crate::geom::house::View;
use crate::settings::{Rgb, Settings};

/// True when the pointer is over the panel, so the camera ignores the mouse.
#[derive(Resource, Default)]
pub struct EguiPointer(pub bool);

#[derive(Resource, Default)]
pub struct Frames(pub u64);

fn slider(ui: &mut egui::Ui, label: &str, value: &mut f32, range: RangeInclusive<f32>, step: f64) {
    ui.add(egui::Slider::new(value, range).step_by(step).text(label));
}

fn count(ui: &mut egui::Ui, label: &str, value: &mut u32, range: RangeInclusive<u32>) {
    ui.add(egui::Slider::new(value, range).text(label));
}

fn color(ui: &mut egui::Ui, label: &str, value: &mut Rgb) {
    ui.horizontal(|ui| {
        ui.color_edit_button_srgb(value);
        ui.label(label);
    });
}

fn info(s: &Settings) -> String {
    match s.view {
        View::Tiles => "a 1.4 × 1.0 m panel of tiles, only in the shader, seen from above · down the slope is toward the bottom of the screen".into(),
        View::Tile => "one roof tile, only in the shader, seen from above · down the slope is toward the bottom of the screen".into(),
        View::House => format!("2 houses, 2.6 × 3.2 m: timber-framed walls and gables, with a plank roof (left) and a tile roof (right) · pitch {}°", s.roof.pitch),
        View::Wall => "wall: 9 beams and 5 plaster panels · the brace cuts its opening into 2 panels".into(),
        View::Panel => "plaster panel 1.2 × 1.6 m, seen from above · the bottom of the wall is at the bottom of the screen".into(),
        View::Roof => format!("roof: 2 slabs with the planks layer, joined to the sides of a ridge beam · pitch {}°", s.roof.pitch),
        View::Plank => "plank 2 m × 30 cm, seen from above".into(),
        View::Beam => format!("bevel {} · {} segment(s) · {:?} normals", s.beam.bevel, s.beam.segments, s.beam.normals),
    }
}

pub fn panel(
    mut contexts: EguiContexts,
    mut settings: ResMut<Settings>,
    args: Res<Args>,
    frames: Res<Frames>,
    mut pointer: ResMut<EguiPointer>,
    mut redraw: MessageWriter<RequestRedraw>,
    mut status: Local<String>,
) -> Result {
    if args.hide_gui {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let mut s = settings.clone();
    egui::Window::new("House").default_pos([10.0, 10.0]).default_width(340.0).default_height(700.0).vscroll(true).show(ctx, |ui| {
        ui.label(info(&s));
        ui.label(format!("{} frames drawn", frames.0));
        ui.horizontal(|ui| {
            if ui.button("Save").clicked() {
                *status = match s.save() {
                    Ok(()) => format!("saved to {}", Settings::path().display()),
                    Err(e) => format!("could not save: {e}"),
                };
            }
            if ui.button("Defaults").clicked() {
                s = Settings { view: s.view, ..default() };
                status.clear();
            }
        });
        if !status.is_empty() {
            ui.label(status.as_str());
        }
        egui::ComboBox::from_label("view").selected_text(s.view.name()).show_ui(ui, |ui| {
            for view in View::ALL {
                ui.selectable_value(&mut s.view, view, view.name());
            }
        });

        egui::CollapsingHeader::new("Beam").show(ui, |ui| {
            let b = &mut s.beam;
            slider(ui, "width", &mut b.width, 0.05..=0.6, 0.01);
            slider(ui, "height", &mut b.height, 0.05..=0.6, 0.01);
            slider(ui, "length", &mut b.length, 0.3..=4.0, 0.05);
            slider(ui, "bevel size", &mut b.bevel, 0.0..=0.12, 0.002);
            count(ui, "bevel segments", &mut b.segments, 1..=8);
            count(ui, "length segments", &mut b.length_segments, 1..=32);
            egui::ComboBox::from_label("normals").selected_text(format!("{:?}", b.normals)).show_ui(ui, |ui| {
                for mode in [NormalMode::Flat, NormalMode::Smooth, NormalMode::Weighted] {
                    ui.selectable_value(&mut b.normals, mode, format!("{mode:?}"));
                }
            });
            slider(ui, "weight power", &mut b.power, 0.0..=8.0, 0.1);
            color(ui, "color (wood off)", &mut b.color);
            slider(ui, "roughness", &mut b.roughness, 0.0..=1.0, 0.01);
            ui.checkbox(&mut b.compare, "compare normals");
        });

        egui::CollapsingHeader::new("Outline").show(ui, |ui| {
            let o = &mut s.outline;
            ui.checkbox(&mut o.on, "on");
            slider(ui, "width (px)", &mut o.line_width, 0.0..=10.0, 0.1);
            slider(ui, "wobble", &mut o.wobble, 0.0..=1.5, 0.01);
            slider(ui, "wobble scale", &mut o.wobble_scale, 0.5..=30.0, 0.1);
            color(ui, "color", &mut o.color);
            ui.checkbox(&mut o.boil, "boil (redraw noise)");
            slider(ui, "boil per second", &mut o.boil_fps, 1.0..=24.0, 1.0);
            slider(ui, "crease", &mut o.crease, 0.02..=1.0, 0.01);
            slider(ui, "depth edge", &mut o.depth_edge, 0.005..=0.3, 0.005);
            ui.checkbox(&mut o.world_noise, "noise in world space");
            slider(ui, "fade start (m)", &mut o.fade_start, 1.0..=50.0, 0.5);
            slider(ui, "fade end (m)", &mut o.fade_end, 1.0..=80.0, 0.5);
        });

        egui::CollapsingHeader::new("Wood: layer 1 (smears)").show(ui, |ui| {
            let w = &mut s.wood;
            ui.checkbox(&mut w.on, "on");
            color(ui, "base", &mut w.base);
            color(ui, "light smear", &mut w.light);
            color(ui, "dark smear", &mut w.dark);
            slider(ui, "strength", &mut w.strength, 0.0..=1.0, 0.01);
            slider(ui, "scale (per m)", &mut w.scale, 1.0..=40.0, 0.5);
            slider(ui, "stretch", &mut w.stretch, 1.0..=30.0, 0.5);
            slider(ui, "light amount", &mut w.light_amount, 0.0..=1.0, 0.01);
            slider(ui, "dark amount", &mut w.dark_amount, 0.0..=1.0, 0.01);
            slider(ui, "edge softness", &mut w.softness, 0.005..=0.2, 0.005);
            slider(ui, "warp", &mut w.warp, 0.0..=3.0, 0.05);
            slider(ui, "seed", &mut w.seed, 0.0..=50.0, 1.0);
        });

        egui::CollapsingHeader::new("Wood: layer 2 (grain strokes)").show(ui, |ui| {
            let g = &mut s.grain;
            ui.checkbox(&mut g.on, "on");
            color(ui, "color", &mut g.color);
            slider(ui, "strength", &mut g.strength, 0.0..=1.0, 0.01);
            slider(ui, "density", &mut g.density, 0.0..=1.0, 0.01);
            slider(ui, "cell length (m)", &mut g.cell_length, 0.05..=1.0, 0.01);
            slider(ui, "cell width (m)", &mut g.cell_width, 0.01..=0.2, 0.005);
            slider(ui, "stroke length (m)", &mut g.length, 0.02..=0.8, 0.01);
            slider(ui, "half width (m)", &mut g.width, 0.0005..=0.02, 0.0005);
            slider(ui, "taper", &mut g.taper, 0.2..=4.0, 0.05);
            slider(ui, "bend", &mut g.bend, 0.0..=3.0, 0.05);
            slider(ui, "tilt (rad)", &mut g.angle, 0.0..=0.3, 0.005);
            slider(ui, "edge softness", &mut g.softness, 0.0002..=0.005, 0.0001);
            slider(ui, "seed", &mut g.seed, 0.0..=50.0, 1.0);
        });

        egui::CollapsingHeader::new("Roof planks").show(ui, |ui| {
            let r = &mut s.roof;
            slider(ui, "pitch (°)", &mut r.pitch, 15.0..=60.0, 1.0);
            slider(ui, "board width (m)", &mut r.plank_width, 0.05..=0.5, 0.005);
            slider(ui, "seam (m)", &mut r.seam, 0.0..=0.03, 0.001);
            color(ui, "seam color", &mut r.seam_color);
            slider(ui, "board lightness change", &mut r.variation, 0.0..=0.3, 0.005);
            slider(ui, "light upper edge", &mut r.edge_light, 0.0..=1.0, 0.01);
            slider(ui, "dark lower edge", &mut r.edge_dark, 0.0..=1.0, 0.01);
            slider(ui, "edge size (m)", &mut r.edge_size, 0.002..=0.05, 0.001);
            slider(ui, "normal: curve", &mut r.curve, 0.0..=0.6, 0.01);
            slider(ui, "normal: warp", &mut r.warp, 0.0..=0.4, 0.01);
        });

        egui::CollapsingHeader::new("Plaster").show(ui, |ui| {
            let p = &mut s.plaster;
            color(ui, "base", &mut p.base);
            color(ui, "light blotch", &mut p.light);
            color(ui, "dark blotch", &mut p.dark);
            slider(ui, "blotch strength", &mut p.strength, 0.0..=1.0, 0.01);
            slider(ui, "blotch scale (per m)", &mut p.scale, 0.5..=20.0, 0.1);
            slider(ui, "light amount", &mut p.light_amount, 0.0..=1.0, 0.01);
            slider(ui, "dark amount", &mut p.dark_amount, 0.0..=1.0, 0.01);
            slider(ui, "blotch softness", &mut p.softness, 0.005..=0.3, 0.005);
            slider(ui, "warp", &mut p.warp, 0.0..=3.0, 0.05);
            slider(ui, "vertical smudges", &mut p.streak, 0.0..=0.3, 0.005);
            slider(ui, "smudge scale (per m)", &mut p.streak_scale, 1.0..=40.0, 0.5);
            slider(ui, "smudge stretch", &mut p.streak_stretch, 1.0..=20.0, 0.5);
            color(ui, "edge shadow color", &mut p.edge_color);
            slider(ui, "edge shadow", &mut p.edge, 0.0..=1.0, 0.01);
            slider(ui, "edge size (m)", &mut p.edge_size, 0.01..=0.3, 0.005);
            slider(ui, "bottom edge ×", &mut p.edge_bottom, 0.5..=4.0, 0.05);
            slider(ui, "seed", &mut p.seed, 0.0..=50.0, 1.0);
        });

        egui::CollapsingHeader::new("Tile").show(ui, |ui| {
            let t = &mut s.tile;
            slider(ui, "width (m)", &mut t.width, 0.05..=0.6, 0.005);
            slider(ui, "height (m)", &mut t.height, 0.05..=0.6, 0.005);
            slider(ui, "corner radius (m)", &mut t.radius, 0.0..=0.06, 0.001);
            slider(ui, "bottom narrowing", &mut t.taper, 0.0..=0.3, 0.005);
            slider(ui, "narrowing randomness", &mut t.side_jitter, 0.0..=0.3, 0.005);
            slider(ui, "narrowing height (× height)", &mut t.curve, 0.02..=0.6, 0.01);
            slider(ui, "seed", &mut t.seed, 0.0..=50.0, 1.0);
            slider(ui, "fbm texture", &mut t.noise, 0.0..=1.0, 0.01);
            slider(ui, "fbm frequency (per m)", &mut t.noise_scale, 0.5..=120.0, 0.5);
            slider(ui, "gradient (lighter at the bottom)", &mut t.gradient, 0.0..=0.6, 0.01);
            color(ui, "color", &mut t.color);
            color(ui, "gap and underlay", &mut t.gap_color);
            slider(ui, "dark edge", &mut t.edge_dark, 0.0..=1.0, 0.01);
            slider(ui, "bevel width (m)", &mut t.bevel, 0.001..=0.08, 0.001);
            slider(ui, "bevel strength", &mut t.bevel_strength, 0.0..=3.0, 0.05);
            slider(ui, "tilt (lower edge up)", &mut t.tilt, -0.5..=0.5, 0.01);
            slider(ui, "shadow offset (m)", &mut t.shadow_offset, 0.0..=0.08, 0.001);
            slider(ui, "shadow softness (m)", &mut t.shadow_softness, 0.001..=0.08, 0.001);
            slider(ui, "shadow strength", &mut t.shadow_strength, 0.0..=1.0, 0.01);
            slider(ui, "grid: row spacing (m)", &mut t.exposure, 0.04..=0.4, 0.002);
            slider(ui, "grid: gap in a row (m)", &mut t.gap, 0.0..=0.05, 0.001);
            slider(ui, "grid: lightness change", &mut t.color_var, 0.0..=0.4, 0.005);
            slider(ui, "grid: color change", &mut t.hue_var, 0.0..=0.6, 0.005);
            slider(ui, "grid: width change", &mut t.width_var, 0.0..=0.9, 0.01);
            ui.checkbox(&mut t.lines, "outline lines");
            slider(ui, "line strength", &mut t.line_strength, 0.0..=1.0, 0.01);
            slider(ui, "grid: tilt change", &mut t.tilt_var, 0.0..=0.3, 0.005);
            slider(ui, "grid: row wave (m)", &mut t.row_wave, 0.0..=0.05, 0.001);
            slider(ui, "roof: row thickness (m)", &mut t.thick, 0.005..=0.1, 0.001);
        });
    });
    pointer.0 = ctx.egui_wants_pointer_input() || ctx.is_pointer_over_egui();
    if s != *settings {
        *settings = s;
        redraw.write(RequestRedraw);
    }
    Ok(())
}
