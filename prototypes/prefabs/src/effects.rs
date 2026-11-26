use bevy::prelude::*;

/// Puffs of smoke rise from this point.
#[derive(Component)]
pub struct SmokeSource {
    pub every: f32,
    pub size: f32,
    pub timer: f32,
}

impl SmokeSource {
    pub fn new(every: f32, size: f32) -> Self {
        SmokeSource { every, size, timer: 0.0 }
    }
}

#[derive(Component)]
struct Puff {
    age: f32,
    life: f32,
    size: f32,
    drift: Vec3,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    /// Forward and back, like a saw.
    Saw,
    /// Small bows, like kneading dough or tending an oven.
    Knead,
}

/// A meeple that works in place. `base` is its resting translation; `forward` is its facing direction.
#[derive(Component)]
pub struct Working {
    pub motion: Motion,
    pub base: Vec3,
    pub forward: Vec3,
}

/// A log on the saw trestle: it gets shorter, then a new log starts.
#[derive(Component)]
pub struct Shrinking {
    pub period: f32,
    pub shortest: f32,
}

#[derive(Resource)]
struct EffectAssets {
    puff: Handle<Mesh>,
    smoke: Handle<StandardMaterial>,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, setup).add_systems(Update, (emit, rise, work, shrink));
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.insert_resource(EffectAssets {
        puff: meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap()),
        smoke: materials.add(StandardMaterial { base_color: Srgba::hex("#e6e2dc").unwrap().into(), perceptual_roughness: 1.0, ..default() }),
    });
}

fn emit(mut commands: Commands, time: Res<Time>, effects: Res<EffectAssets>, mut sources: Query<(Entity, &mut SmokeSource)>) {
    for (entity, mut source) in &mut sources {
        source.timer -= time.delta_secs();
        if source.timer > 0.0 {
            continue;
        }
        source.timer += source.every;
        let k = time.elapsed_secs() * 1.7;
        commands.spawn((
            Mesh3d(effects.puff.clone()),
            MeshMaterial3d(effects.smoke.clone()),
            Transform::from_scale(Vec3::splat(0.01)),
            Puff { age: 0.0, life: 3.0, size: source.size, drift: Vec3::new(k.sin() * 0.05, 0.25, k.cos() * 0.05 + 0.06) },
            ChildOf(entity),
        ));
    }
}

fn rise(mut commands: Commands, time: Res<Time>, mut puffs: Query<(Entity, &mut Puff, &mut Transform)>) {
    let dt = time.delta_secs();
    for (entity, mut puff, mut transform) in &mut puffs {
        puff.age += dt;
        if puff.age >= puff.life {
            commands.entity(entity).despawn();
            continue;
        }
        let t = puff.age / puff.life;
        transform.translation += puff.drift * dt;
        let grow = (t * 4.0).min(1.0);
        let fade = 1.0 - ((t - 0.6) / 0.4).clamp(0.0, 1.0);
        transform.scale = Vec3::splat(puff.size * (0.5 + t) * grow * fade + 0.001);
    }
}

fn work(time: Res<Time>, mut workers: Query<(&Working, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (working, mut transform) in &mut workers {
        *transform = pose(working.motion, working.base, working.forward, t);
    }
}

/// The transform of a meeple that works in place at `base`, facing `forward`, at time `t`.
pub fn pose(motion: Motion, base: Vec3, forward: Vec3, t: f32) -> Transform {
    let facing = Quat::from_rotation_y(forward.x.atan2(forward.z));
    match motion {
        Motion::Saw => Transform::from_translation(base + forward * ((t * 7.0).sin() * 0.035))
            .with_rotation(facing * Quat::from_rotation_x((t * 7.0).sin() * 0.08)),
        Motion::Knead => {
            let bow = ((t * 4.0).sin() * 0.5 + 0.5) * 0.25;
            Transform::from_translation(base).with_rotation(facing * Quat::from_rotation_x(bow))
        }
    }
}

fn shrink(time: Res<Time>, mut logs: Query<(&Shrinking, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (log, mut transform) in &mut logs {
        let f = (t % log.period) / log.period;
        transform.scale.z = 1.0 - f * (1.0 - log.shortest);
    }
}
