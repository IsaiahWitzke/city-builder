use std::f32::consts::PI;
use std::path::PathBuf;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;

use super::prefabs::{town_road, BUILDING_X, BUILDING_Z, ROAD_Z};
use super::{in_scene, spawn_building, Ctx, Mode, SceneKind, YARD};
use crate::buildings;
use crate::cart::{self, Load};
use crate::kit::Pack;
use crate::meeple::{self, Carry, Look, MeepleSpec, Shape};
use crate::people::{Cart, Route, Routes, Walker};
use crate::prefab::{Builder, BuildingKit, Model, Wall};
use crate::{show, SceneStatus};

const FAMILIES: [(&str, &str); 3] = [("Blue", "#3d6fd6"), ("Gold", "#e8b62a"), ("Purple", "#8e4fc4")];
const HOUSE_X: [f32; 2] = [-3.0, 3.0];
const HOUSE_Z: f32 = 4.0;
/// The middle red of the roof gradients in the Fantasy Town color map. Strong reds (the roof
/// gradients) are replaced by the family color, with their brightness relative to this red.
const ROOF_RED: f32 = 205.0;

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum FamilyView {
    None,
    Banner,
    Roof,
    Sign,
    All,
}

impl FamilyView {
    const ALL: [FamilyView; 5] = [FamilyView::None, FamilyView::Banner, FamilyView::Roof, FamilyView::Sign, FamilyView::All];

    fn name(self) -> &'static str {
        match self {
            FamilyView::None => "1 none",
            FamilyView::Banner => "2 banner on a pole",
            FamilyView::Roof => "3 roof in the family color",
            FamilyView::Sign => "4 sign over the door",
            FamilyView::All => "5 banner, roof, and sign",
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Tag {
    Banner,
    PlainRoof,
    ColoredRoof,
    Sign,
    CartCloth,
}

impl Tag {
    fn visible(self, view: FamilyView) -> bool {
        match self {
            Tag::Banner => matches!(view, FamilyView::Banner | FamilyView::All),
            Tag::PlainRoof => !matches!(view, FamilyView::Roof | FamilyView::All),
            Tag::ColoredRoof => matches!(view, FamilyView::Roof | FamilyView::All),
            Tag::Sign => matches!(view, FamilyView::Sign | FamilyView::All),
            Tag::CartCloth => view != FamilyView::None,
        }
    }
}

/// Replaces every mesh material of this glTF model with `0` once the model is ready.
#[derive(Component)]
struct Recolor(Handle<StandardMaterial>);

pub fn plugin(app: &mut App) {
    app.insert_resource(FamilyView::None)
        .add_observer(recolor)
        .add_systems(Update, (keys, show_tags).chain().run_if(in_scene(SceneKind::Families)));
}

pub fn spawn(ctx: &mut Ctx, root: Entity) {
    let view = FamilyView::ALL[ctx.args.option.min(FamilyView::ALL.len() - 1)];
    ctx.commands.insert_resource(view);
    ctx.town_grass(root);
    town_road(ctx, root, ROAD_Z, None, BuildingKit::Town);

    let colors: Vec<Handle<StandardMaterial>> = FAMILIES.iter().map(|(_, hex)| ctx.flat(hex)).collect();
    let roofs: Vec<Handle<StandardMaterial>> = FAMILIES.iter().map(|(_, hex)| roof_material(ctx, hex)).collect();
    let owners = [0, 1, 0, 2];
    for (k, builder) in buildings::all(BuildingKit::Town).into_iter().enumerate() {
        let (width, depth) = buildings::SIZES[k];
        let size = Vec2::new(width as f32 + 2.4, ROAD_Z - BUILDING_Z + depth as f32 * 0.5 - 0.55);
        ctx.plane(root, size, Vec3::new(BUILDING_X[k], 0.002, BUILDING_Z - depth as f32 * 0.5 + size.y * 0.5), YARD);
        let transform = Transform::from_xyz(BUILDING_X[k], 0.0, BUILDING_Z);
        building(ctx, root, builder, transform, owners[k], &colors, &roofs, view);
    }
    for (k, x) in HOUSE_X.into_iter().enumerate() {
        ctx.plane(root, Vec2::new(3.0, 2.2), Vec3::new(x, 0.002, ROAD_Z + 0.55 + 1.1), YARD);
        let transform = Transform::from_xyz(x, 0.0, HOUSE_Z).with_rotation(Quat::from_rotation_y(PI));
        let upper = if k == 0 { Wall::Timber } else { Wall::Stone };
        building(ctx, root, buildings::house(upper, k == 1), transform, 1 + k, &colors, &roofs, view);
    }

    let out = ROAD_Z - 0.25;
    let back = ROAD_Z + 0.25;
    let yard = BUILDING_Z + 1.55;
    let [mill, bakery, sawmill, workshop] = BUILDING_X;
    let routes = vec![
        Route::new(&[Vec2::new(mill + 0.3, yard), Vec2::new(mill + 1.4, out), Vec2::new(bakery - 1.0, out), Vec2::new(bakery - 0.3, yard), Vec2::new(bakery + 0.3, yard + 0.1), Vec2::new(bakery - 0.6, back), Vec2::new(mill + 1.0, back)]),
        Route::new(&[Vec2::new(sawmill + 0.4, yard), Vec2::new(sawmill + 1.6, out), Vec2::new(workshop - 1.0, out), Vec2::new(workshop - 0.3, yard), Vec2::new(workshop + 0.3, yard + 0.1), Vec2::new(workshop - 0.6, back), Vec2::new(sawmill + 1.2, back)]),
        Route::new(&[Vec2::new(-9.0, back + 0.15), Vec2::new(9.0, back + 0.15), Vec2::new(9.0, out - 0.15), Vec2::new(-9.0, out - 0.15)]),
    ];
    ctx.commands.insert_resource(Routes(routes));
    let cloth_mesh = ctx.meshes.add(Cuboid::new(0.38, 0.05, 0.52));
    for (route, look, load, owner) in [(0, Look::Miller, Load::Flour, 0), (1, Look::Sawyer, Load::Planks, 0)] {
        let walker = meeple::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, root, MeepleSpec { look, carries: &[], carrying: Carry::Nothing, shapes: &[Shape::Peg], transform: Transform::default() });
        ctx.commands.entity(walker).insert(Walker { route, distance: 0.0, speed: 0.55 });
        let parts = cart::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, &ctx.wood, root, load, None, None);
        ctx.commands.entity(parts.root).insert(Cart { puller: walker, behind: 0.55 });
        ctx.commands.spawn((
            Mesh3d(cloth_mesh.clone()),
            MeshMaterial3d(colors[owner].clone()),
            Transform::from_xyz(0.0, 0.36, -0.02),
            Tag::CartCloth,
            show(Tag::CartCloth.visible(view)),
            ChildOf(parts.root),
        ));
    }
    for (k, look) in [Look::Baker, Look::Carpenter, Look::Plain, Look::Miller].into_iter().enumerate() {
        let walker = meeple::spawn(&mut ctx.commands, &ctx.assets, &ctx.meeple, root, MeepleSpec { look, carries: &[Carry::Bread], carrying: if k % 2 == 0 { Carry::Bread } else { Carry::Nothing }, shapes: &[Shape::Peg], transform: Transform::default() });
        ctx.commands.entity(walker).insert(Walker { route: 2, distance: k as f32 * 9.0, speed: 0.5 });
    }

    ctx.commands.insert_resource(SceneStatus(String::new()));
}

/// Spawns `builder` with its roof twice: once plain, once in the family color, and adds a banner and a sign.
fn building(
    ctx: &mut Ctx,
    parent: Entity,
    mut builder: Builder,
    transform: Transform,
    owner: usize,
    colors: &[Handle<StandardMaterial>],
    roofs: &[Handle<StandardMaterial>],
    view: FamilyView,
) {
    let is_roof = |model: &Model| matches!(model, Model::Gltf(Pack::Town, name) if name.starts_with("roof"));
    let roof_parts: Vec<_> = builder.parts.iter().filter(|p| is_roof(&p.model) && p.until == crate::prefab::Stage::Operating).map(|p| (p.model, p.transform)).collect();
    builder.parts.retain(|p| !is_roof(&p.model));
    let h = builder.half();
    let root = spawn_building(ctx, parent, builder, transform, Mode::Operating);
    for (model, part_transform) in roof_parts {
        let Model::Gltf(pack, name) = model else { continue };
        for (tag, recolor) in [(Tag::PlainRoof, None), (Tag::ColoredRoof, Some(roofs[owner].clone()))] {
            let mut entity = ctx.commands.spawn((pack.scene(&ctx.assets, name), part_transform, tag, show(tag.visible(view)), ChildOf(root)));
            if let Some(material) = recolor {
                entity.insert(Recolor(material));
            }
        }
    }

    let pole = ctx.meshes.add(Cylinder::new(0.025, 1.5));
    let flag = ctx.meshes.add(Cuboid::new(0.02, 0.28, 0.4));
    let wood = ctx.flat("#6b4a2b");
    let banner = ctx
        .commands
        .spawn((Transform::from_xyz(h.x + 0.25, 0.0, h.y + 0.25), Tag::Banner, show(Tag::Banner.visible(view)), ChildOf(root)))
        .id();
    ctx.commands.spawn((Mesh3d(pole), MeshMaterial3d(wood.clone()), Transform::from_xyz(0.0, 0.75, 0.0), ChildOf(banner)));
    ctx.commands.spawn((Mesh3d(flag), MeshMaterial3d(colors[owner].clone()), Transform::from_xyz(0.0, 1.32, 0.21), ChildOf(banner)));

    let rod = ctx.meshes.add(Cuboid::new(0.025, 0.025, 0.28));
    let board = ctx.meshes.add(Cuboid::new(0.3, 0.2, 0.025));
    let sign = ctx
        .commands
        .spawn((Transform::from_xyz(h.x - 0.2, 0.0, h.y), Tag::Sign, show(Tag::Sign.visible(view)), ChildOf(root)))
        .id();
    ctx.commands.spawn((Mesh3d(rod), MeshMaterial3d(wood), Transform::from_xyz(0.0, 0.88, 0.14), ChildOf(sign)));
    ctx.commands.spawn((Mesh3d(board), MeshMaterial3d(colors[owner].clone()), Transform::from_xyz(0.0, 0.74, 0.24), ChildOf(sign)));
}

/// The Fantasy Town color map with its roof reds replaced by `hex`, keeping the light and dark shades.
fn roof_material(ctx: &mut Ctx, hex: &str) -> Handle<StandardMaterial> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/town/Textures/colormap.png");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let mut image = Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::default())
        .unwrap()
        .convert(TextureFormat::Rgba8UnormSrgb)
        .unwrap();
    let family = Srgba::hex(hex).unwrap();
    let target = [family.red, family.green, family.blue].map(|c| c * 255.0);
    let data = image.data.as_mut().unwrap();
    for px in data.chunks_exact_mut(4) {
        let (r, g, b) = (px[0] as f32, px[1] as f32, px[2] as f32);
        if r > 150.0 && r - g > 90.0 && r - b > 70.0 {
            let shade = r / ROOF_RED;
            for c in 0..3 {
                px[c] = (target[c] * shade).min(255.0) as u8;
            }
        }
    }
    let image = ctx.images.add(image);
    ctx.materials.add(StandardMaterial { base_color_texture: Some(image), perceptual_roughness: 0.9, reflectance: 0.2, ..default() })
}

fn recolor(
    ready: On<bevy::world_serialization::WorldInstanceReady>,
    recolors: Query<&Recolor>,
    children: Query<&Children>,
    mut materials: Query<&mut MeshMaterial3d<StandardMaterial>>,
) {
    let Ok(recolor) = recolors.get(ready.entity) else { return };
    for entity in children.iter_descendants(ready.entity) {
        if let Ok(mut material) = materials.get_mut(entity) {
            material.0 = recolor.0.clone();
        }
    }
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut view: ResMut<FamilyView>) {
    if keys.just_pressed(KeyCode::KeyV) {
        let i = FamilyView::ALL.iter().position(|&v| v == *view).unwrap();
        *view = FamilyView::ALL[(i + 1) % FamilyView::ALL.len()];
    }
}

fn show_tags(view: Res<FamilyView>, mut tagged: Query<(&Tag, &mut Visibility)>, mut status: ResMut<SceneStatus>) {
    if view.is_changed() || status.0.is_empty() {
        for (tag, mut visibility) in &mut tagged {
            *visibility = show(tag.visible(*view));
        }
        status.0 = format!(
            "Shows: {}   Families: Blue owns the grain mill and the sawmill, Gold the bakery and the left house, Purple the workshop and the right house. Carts show the seller's color; meeples show no family.",
            view.name()
        );
    }
}
