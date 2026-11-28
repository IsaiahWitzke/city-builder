use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

use crate::ui::EguiPointer;

/// Left drag: rotate around the target. Right drag: pan. Scroll: zoom.
#[derive(Component, Clone, Copy)]
pub struct Orbit {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Orbit {
    pub fn new(position: Vec3, target: Vec3) -> Self {
        let offset = position - target;
        let distance = offset.length();
        Orbit { target, yaw: offset.x.atan2(offset.z), pitch: (offset.y / distance).asin(), distance }
    }

    pub fn transform(&self) -> Transform {
        let offset = Vec3::new(self.pitch.cos() * self.yaw.sin(), self.pitch.sin(), self.pitch.cos() * self.yaw.cos()) * self.distance;
        Transform::from_translation(self.target + offset).looking_at(self.target, Vec3::Y)
    }
}

pub fn orbit(
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    pointer: Res<EguiPointer>,
    mut cameras: Query<(&mut Orbit, &mut Transform)>,
) {
    if pointer.0 {
        return;
    }
    for (mut cam, mut transform) in &mut cameras {
        let before = *cam;
        if mouse.pressed(MouseButton::Left) {
            cam.yaw -= motion.delta.x * 0.006;
            cam.pitch = (cam.pitch + motion.delta.y * 0.006).clamp(-1.55, 1.5705);
        }
        if mouse.pressed(MouseButton::Right) {
            let right = transform.right();
            let up = transform.up();
            let speed = cam.distance * 0.0015;
            cam.target += (-right * motion.delta.x + up * motion.delta.y) * speed;
        }
        let lines = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
        };
        cam.distance = (cam.distance * (1.0 - lines.clamp(-3.0, 3.0) * 0.1)).clamp(0.2, 60.0);
        let moved = cam.target != before.target || cam.yaw != before.yaw || cam.pitch != before.pitch || cam.distance != before.distance;
        if moved {
            *transform = cam.transform();
        }
    }
}
