use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

#[derive(Component, Clone, Copy)]
pub struct OrbitCamera {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl OrbitCamera {
    pub fn transform(&self) -> Transform {
        let offset = Vec3::new(
            self.pitch.cos() * self.yaw.sin(),
            self.pitch.sin(),
            self.pitch.cos() * self.yaw.cos(),
        ) * self.distance;
        Transform::from_translation(self.focus + offset).looking_at(self.focus, Vec3::Y)
    }
}

/// While set, a left drag does not rotate the camera (a tool uses the drag).
#[derive(Resource, Default)]
pub struct CameraLock(pub bool);

pub fn orbit_camera(
    lock: Res<CameraLock>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    mut cameras: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (mut cam, mut transform) in &mut cameras {
        if mouse.pressed(MouseButton::Left) && !lock.0 {
            cam.yaw -= motion.delta.x * 0.006;
            cam.pitch = (cam.pitch + motion.delta.y * 0.006).clamp(0.15, 1.45);
        }

        let forward = Vec3::new(-cam.yaw.sin(), 0.0, -cam.yaw.cos());
        let right = Vec3::new(-forward.z, 0.0, forward.x);
        let pan_speed = cam.distance * 0.0015;
        if mouse.pressed(MouseButton::Right) {
            cam.focus += (-right * motion.delta.x + forward * motion.delta.y) * pan_speed;
        }

        let mut key_pan = Vec3::ZERO;
        if keys.pressed(KeyCode::KeyW) { key_pan += forward; }
        if keys.pressed(KeyCode::KeyS) { key_pan -= forward; }
        if keys.pressed(KeyCode::KeyD) { key_pan += right; }
        if keys.pressed(KeyCode::KeyA) { key_pan -= right; }
        let key_speed = cam.distance * 0.8 * dt;
        cam.focus += key_pan * key_speed;
        if keys.pressed(KeyCode::KeyQ) { cam.yaw += 1.5 * dt; }
        if keys.pressed(KeyCode::KeyE) { cam.yaw -= 1.5 * dt; }

        let lines = match scroll.unit {
            MouseScrollUnit::Line => scroll.delta.y,
            MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
        };
        cam.distance = (cam.distance * (1.0 - lines.clamp(-3.0, 3.0) * 0.1)).clamp(2.0, 80.0);

        *transform = cam.transform();
    }
}
