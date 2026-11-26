mod building_materials;
mod cage;
mod camera;
mod fantasy;
mod ground;
mod lighting;
mod obj;
mod openings;
mod roads;
mod textures;

use std::f32::consts::PI;

use bevy::anti_alias::fxaa::Fxaa;
use bevy::light::{DirectionalLightShadowMap, NotShadowCaster};
use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use building_materials::BuildingMaterials;
use cage::{Cell, MeshBuilder, Roof};
use camera::{orbit_camera, OrbitCamera};
use fantasy::{Shared, Upper};
use obj::Library;
use roads::Kind;
use textures::{GroundTextures, TextureSet};

const STOREY: f32 = 0.625;
/// Kenney wall pieces have their windows on local Z. One quarter turn puts them on local X,
/// the side that the gable roof slopes face, so that facades face the street.
const WALL_TURNS: u8 = 1;

#[derive(Resource)]
struct Args {
    screenshot: Option<String>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    focus: Vec3,
    kenney_palette: bool,
    textures: TextureSet,
    painted: bool,
    kit: Kit,
    cozy_buildings: bool,
    lighting: usize,
}

impl Args {
    fn parse() -> Self {
        let mut args = Args {
            screenshot: None,
            yaw: 35.0,
            pitch: 38.0,
            distance: 17.0,
            focus: Vec3::new(0.0, 0.4, 0.0),
            kenney_palette: false,
            textures: TextureSet::Cozy,
            painted: false,
            kit: Kit::Fantasy,
            cozy_buildings: true,
            lighting: 0,
        };
        let mut it = std::env::args().skip(1);
        while let Some(flag) = it.next() {
            match flag.as_str() {
                "--screenshot" => args.screenshot = it.next(),
                "--yaw" => args.yaw = it.next().unwrap().parse().unwrap(),
                "--pitch" => args.pitch = it.next().unwrap().parse().unwrap(),
                "--distance" => args.distance = it.next().unwrap().parse().unwrap(),
                "--focus" => {
                    let v: Vec<f32> = it.next().unwrap().split(',').map(|s| s.parse().unwrap()).collect();
                    args.focus = Vec3::new(v[0], v[1], v[2]);
                }
                "--kenney-palette" => args.kenney_palette = true,
                "--textures" => {
                    args.textures = match it.next().as_deref() {
                        Some("retro") => TextureSet::Retro,
                        Some("toy") => TextureSet::Toy,
                        Some("cozy") => TextureSet::Cozy,
                        other => panic!("--textures must be retro, toy, or cozy, not {other:?}"),
                    }
                }
                "--building-textures" => {
                    args.cozy_buildings = match it.next().as_deref() {
                        Some("kenney") => false,
                        Some("cozy") => true,
                        other => panic!("--building-textures must be kenney or cozy, not {other:?}"),
                    }
                }
                "--lighting" => args.lighting = it.next().unwrap().parse::<usize>().unwrap() % lighting::PRESETS.len(),
                "--kit" => {
                    args.kit = match it.next().as_deref() {
                        Some("modular") => Kit::Modular,
                        Some("fantasy") => Kit::Fantasy,
                        other => panic!("--kit must be modular or fantasy, not {other:?}"),
                    }
                }
                "--paths" => {
                    args.painted = match it.next().as_deref() {
                        Some("ribbon") => false,
                        Some("painted") => true,
                        other => panic!("--paths must be ribbon or painted, not {other:?}"),
                    }
                }
                other => panic!("unknown argument {other}"),
            }
        }
        args
    }
}

#[derive(Resource)]
struct Palettes {
    kenney: Handle<Image>,
    medieval: Handle<Image>,
    material: Handle<StandardMaterial>,
    medieval_active: bool,
}

#[derive(Resource)]
struct View {
    textures: TextureSet,
    painted: bool,
    kit: Kit,
    cozy_buildings: bool,
}

/// Which Kenney pack builds the rows and the single houses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kit {
    Modular,
    Fantasy,
}

/// Buildings that exist once for each kit.
#[derive(Component)]
struct KitVariant(Kit);

/// Ground and road entities exist once for each texture set. `painted` is `None` for entities
/// that both path techniques show (roads), and `Some(..)` for entities of one technique.
#[derive(Component)]
struct Variant {
    textures: TextureSet,
    painted: Option<bool>,
}

impl Variant {
    fn visible(&self, view: &View) -> bool {
        self.textures == view.textures && self.painted.is_none_or(|p| p == view.painted)
    }
}

#[derive(Component)]
struct Hud;

const CONTROLS: &str = "Left drag / Q E: rotate   Right drag / WASD: pan   Scroll: zoom   P: palette   T: ground textures   G: paths   K: kit   B: building textures";

fn hud_text(view: &View) -> String {
    let textures = match view.textures {
        TextureSet::Retro => "Kenney retro",
        TextureSet::Toy => "toy",
        TextureSet::Cozy => "Grab3D cozy",
    };
    let paths = if view.painted { "painted ground" } else { "ribbons" };
    let kit = match view.kit {
        Kit::Modular => "Kenney Modular Buildings",
        Kit::Fantasy => "Kenney Retro Fantasy Kit",
    };
    let buildings = if view.cozy_buildings { "Grab3D cozy" } else { "Kenney" };
    format!(
        "{CONTROLS}\nGround: {textures}   Paths and tracks: {paths}   Rows and single houses: {kit}   Building textures: {buildings}"
    )
}

fn main() {
    let args = Args::parse();
    App::new()
        .insert_resource(lighting::Lighting::new(args.lighting))
        .insert_resource(args)
        .insert_resource(DirectionalLightShadowMap { size: 4096 })
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Prototype 1: building generation".into(),
                        resolution: (1440, 900).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, (setup, lighting::spawn))
        .add_systems(Update, (lighting::input, lighting::apply).chain())
        .add_systems(
            Update,
            (orbit_camera, toggle_palette, toggle_view, screenshot_and_exit),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    args: Res<Args>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let kenney = assets.load("palettes/kenney.png");
    let medieval = assets.load("palettes/medieval.png");
    let medieval_active = !args.kenney_palette;
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(if medieval_active { medieval.clone() } else { kenney.clone() }),
        perceptual_roughness: 0.9,
        reflectance: 0.2,
        ..default()
    });
    commands.insert_resource(Palettes { kenney, medieval, material: material.clone(), medieval_active });

    let view = View { textures: args.textures, painted: args.painted, kit: args.kit, cozy_buildings: args.cozy_buildings };

    let mut building_materials = BuildingMaterials::new(args.cozy_buildings, material.clone(), &mut images);
    for (index, (kit, parts)) in build_scenes().into_iter().enumerate() {
        for (material_name, mesh) in parts {
            let material = building_materials.get(&material_name, index, &mut materials);
            let mut entity = commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material)));
            if let Some(kit) = kit {
                let visible = kit == view.kit;
                entity.insert((KitVariant(kit), if visible { Visibility::Inherited } else { Visibility::Hidden }));
            }
        }
    }
    commands.insert_resource(building_materials);
    spawn_ground_and_roads(&mut commands, &view, &mut meshes, &mut materials, &mut images);

    let orbit = OrbitCamera {
        focus: args.focus,
        yaw: args.yaw.to_radians(),
        pitch: args.pitch.to_radians(),
        distance: args.distance,
    };
    // SSAO needs MSAA off; FXAA smooths the edges instead.
    commands.spawn((Camera3d::default(), Msaa::Off, Fxaa::default(), orbit.transform(), orbit));

    commands.spawn((
        Hud,
        Text::new(hud_text(&view)),
        TextFont { font_size: 16.0.into(), ..default() },
        Node { position_type: PositionType::Absolute, top: Val::Px(10.0), left: Val::Px(12.0), ..default() },
    ));
    commands.insert_resource(view);
}

fn spawn_ground_and_roads(
    commands: &mut Commands,
    view: &View,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let net = roads::test_network();
    let tiled_ground = meshes.add(ground::plane(1.0));
    let painted_ground = meshes.add(ground::plane(0.0));
    let road_meshes: Vec<Handle<Mesh>> = net
        .edges
        .iter()
        .filter(|e| e.kind == Kind::Road)
        .map(|e| net.ribbon(e, false))
        .chain(net.junctions(Kind::Road))
        .map(|m| meshes.add(m))
        .collect();
    let path_meshes: Vec<Handle<Mesh>> = net
        .edges
        .iter()
        .filter(|e| e.kind != Kind::Road)
        .map(|e| meshes.add(net.ribbon(e, true)))
        .collect();

    for set in TextureSet::ALL {
        let textures = GroundTextures::load(set);
        let textured = |image: Image,
                        scale: f32,
                        alpha_mode: AlphaMode,
                        materials: &mut Assets<StandardMaterial>,
                        images: &mut Assets<Image>| {
            materials.add(StandardMaterial {
                base_color_texture: Some(images.add(image)),
                uv_transform: Affine2::from_scale(Vec2::splat(scale)),
                perceptual_roughness: 1.0,
                reflectance: 0.1,
                alpha_mode,
                ..default()
            })
        };
        let grass = textured(textures.grass.tiling_image(), textures.grass.scale, AlphaMode::Opaque, materials, images);
        let stone = textured(textures.stone.tiling_image(), textures.stone.scale, AlphaMode::Opaque, materials, images);
        let dirt = textured(textures.dirt.tiling_image(), textures.dirt.scale, AlphaMode::Blend, materials, images);
        let painted = textured(ground::bake_painted(&net, &textures), 1.0, AlphaMode::Opaque, materials, images);

        let mut spawn = |mesh: Handle<Mesh>, material: Handle<StandardMaterial>, painted: Option<bool>| {
            let variant = Variant { textures: set, painted };
            let visibility = if variant.visible(view) { Visibility::Inherited } else { Visibility::Hidden };
            commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), NotShadowCaster, variant, visibility));
        };
        spawn(tiled_ground.clone(), grass, Some(false));
        spawn(painted_ground.clone(), painted, Some(true));
        for mesh in &road_meshes {
            spawn(mesh.clone(), stone.clone(), None);
        }
        for mesh in &path_meshes {
            spawn(mesh.clone(), dirt.clone(), Some(false));
        }
    }
}

fn toggle_view(
    keys: Res<ButtonInput<KeyCode>>,
    mut view: ResMut<View>,
    mut variants: Query<(&Variant, &mut Visibility), Without<KitVariant>>,
    mut kits: Query<(&KitVariant, &mut Visibility), Without<Variant>>,
    mut hud: Query<&mut Text, With<Hud>>,
    mut building_materials: ResMut<BuildingMaterials>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if keys.just_pressed(KeyCode::KeyT) {
        view.textures = view.textures.next();
    } else if keys.just_pressed(KeyCode::KeyG) {
        view.painted = !view.painted;
    } else if keys.just_pressed(KeyCode::KeyB) {
        building_materials.toggle(&mut materials);
        view.cozy_buildings = building_materials.cozy;
    } else if keys.just_pressed(KeyCode::KeyK) {
        view.kit = match view.kit {
            Kit::Modular => Kit::Fantasy,
            Kit::Fantasy => Kit::Modular,
        };
    } else {
        return;
    }
    for (variant, mut visibility) in &mut variants {
        *visibility = if variant.visible(&view) { Visibility::Inherited } else { Visibility::Hidden };
    }
    for (kit, mut visibility) in &mut kits {
        *visibility = if kit.0 == view.kit { Visibility::Inherited } else { Visibility::Hidden };
    }
    for mut text in &mut hud {
        text.0 = hud_text(&view);
    }
}

fn wall(builder: &mut MeshBuilder, lib: &mut Library, name: &str, cell: &Cell, base_y: f32) {
    builder.add(lib.get(name), cell, base_y, WALL_TURNS, None);
    for opening in openings::find(lib.get(name)) {
        let (filler, local) = openings::filler(&opening);
        builder.add_transformed(lib.get(filler), local, cell, base_y, WALL_TURNS, None);
    }
}

fn house(lib: &mut Library, cell: &Cell, ground: &str, upper: &str, roof: Roof) -> Vec<(String, Mesh)> {
    let mut builder = MeshBuilder::default();
    wall(&mut builder, lib, ground, cell, 0.0);
    wall(&mut builder, lib, upper, cell, STOREY);
    builder.add(lib.get("roof-gable"), cell, 2.0 * STOREY, 0, Some(roof));
    builder.build()
}

fn jitter(seed: u32) -> f32 {
    let x = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let x = ((x >> ((x >> 28) + 4)) ^ x).wrapping_mul(277_803_737);
    ((x >> 22) ^ x) as f32 / u32::MAX as f32 - 0.5
}

fn curved_row(center: Vec2, start: f32, step: f32, count: usize, seed: u32) -> Vec<Cell> {
    let (r_in, r_out) = (3.0, 4.0);
    let mut angle = start;
    let mut inner = Vec::new();
    let mut outer = Vec::new();
    for i in 0..=count {
        let dir = Vec2::new(angle.cos(), angle.sin());
        let wobble = Vec2::new(jitter(seed + i as u32 * 2), jitter(seed + i as u32 * 2 + 1)) * 0.25;
        inner.push(center + dir * r_in);
        outer.push(center + dir * r_out + wobble);
        angle += step * (1.0 + jitter(seed + 100 + i as u32) * 0.5);
    }
    (0..count).map(|i| [inner[i], outer[i], outer[i + 1], inner[i + 1]]).collect()
}

type Building = Vec<(String, Mesh)>;

/// Every building, with the kit it belongs to. `None`: the fantasy-kit showcase, always visible.
fn build_scenes() -> Vec<(Option<Kit>, Building)> {
    let mut lib = Library::new(obj::MODULAR);
    let mut fantasy_lib = Library::new(obj::FANTASY);
    let mut buildings: Vec<(Option<Kit>, Building)> = Vec::new();
    for building in modular_scenes(&mut lib) {
        buildings.push((Some(Kit::Modular), building));
    }
    for building in fantasy_scenes(&mut fantasy_lib) {
        buildings.push((Some(Kit::Fantasy), building));
    }
    for building in fantasy::showcase(&mut fantasy_lib) {
        buildings.push((None, building));
    }
    buildings
}

fn single_house_cells() -> Vec<Cell> {
    let quads: [[Vec2; 4]; 4] = [
        [Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(0.0, 1.0)],
        [Vec2::new(0.0, 0.0), Vec2::new(1.3, 0.0), Vec2::new(1.0, 1.0), Vec2::new(0.25, 1.0)],
        [Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.5, 1.0), Vec2::new(0.5, 1.0)],
        [Vec2::new(0.0, 0.0), Vec2::new(1.25, 0.2), Vec2::new(1.0, 1.1), Vec2::new(-0.15, 0.8)],
    ];
    quads
        .iter()
        .enumerate()
        .map(|(i, quad)| {
            let offset = Vec2::new(-4.0 + i as f32 * 2.4, 4.5);
            // Start the corners at the south edge, so that the front (local -X) faces the street at z = 3.7.
            [quad[1], quad[2], quad[3], quad[0]].map(|p| p + offset)
        })
        .collect()
}

fn left_row() -> Vec<Cell> {
    curved_row(Vec2::new(-7.0, -1.5), -0.7, 0.26, 6, 1)
}

fn right_row() -> Vec<Cell> {
    curved_row(Vec2::new(7.0, -1.5), PI - 0.85, 0.26, 6, 7)
}

/// In a row, cell `i` shares its local -Z side with cell `i - 1` and its local +Z side with cell `i + 1`.
fn row_shared(i: usize, count: usize) -> Shared {
    Shared { left: i > 0, right: i + 1 < count, back: false }
}

fn fantasy_scenes(lib: &mut Library) -> Vec<Building> {
    let mut buildings = Vec::new();
    for cell in single_house_cells() {
        buildings.push(fantasy::row_house(lib, &cell, "wall-paint-door", Upper::Timber { window: true }, Shared::default()));
    }
    let left = left_row();
    for (i, cell) in left.iter().enumerate() {
        let ground = if i % 2 == 0 { "wall-door" } else { "wall-paint-window" };
        buildings.push(fantasy::row_house(lib, cell, ground, Upper::Timber { window: true }, row_shared(i, left.len())));
    }
    let right = right_row();
    for (i, cell) in right.iter().enumerate() {
        let ground = if i % 3 == 0 { "wall-paint-door" } else { "wall-window" };
        let upper = if i % 2 == 0 { Upper::Plaster } else { Upper::Timber { window: true } };
        buildings.push(fantasy::row_house(lib, cell, ground, upper, row_shared(i, right.len())));
    }
    buildings
}

fn modular_scenes(lib: &mut Library) -> Vec<Building> {
    let mut meshes = Vec::new();

    let single_roofs = [Roof::Default, Roof::Thatch, Roof::Slate, Roof::Moss];
    for (i, cell) in single_house_cells().iter().enumerate() {
        meshes.push(house(lib, cell, "building-door", "building-window", single_roofs[i]));
    }

    let distinct = [Roof::RedTile, Roof::Thatch, Roof::Slate, Roof::OrangeTile, Roof::Moss, Roof::RedTile];
    for (i, cell) in left_row().iter().enumerate() {
        let ground = if i % 2 == 0 { "building-door" } else { "building-window-door-window" };
        meshes.push(house(lib, cell, ground, "building-windows", distinct[i]));
    }

    for (i, cell) in right_row().iter().enumerate() {
        let ground = if i % 3 == 0 { "building-door-window" } else { "building-window" };
        meshes.push(house(lib, cell, ground, "building-windows-sills", Roof::Default));
    }

    meshes
}

fn toggle_palette(
    keys: Res<ButtonInput<KeyCode>>,
    mut palettes: ResMut<Palettes>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !keys.just_pressed(KeyCode::KeyP) {
        return;
    }
    palettes.medieval_active = !palettes.medieval_active;
    let texture = if palettes.medieval_active { palettes.medieval.clone() } else { palettes.kenney.clone() };
    if let Some(mut material) = materials.get_mut(&palettes.material) {
        material.base_color_texture = Some(texture);
    }
}

fn screenshot_and_exit(
    mut commands: Commands,
    args: Res<Args>,
    mut frame: Local<u32>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(path) = &args.screenshot else { return };
    *frame += 1;
    if *frame == 90 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
    }
    if *frame == 150 {
        exit.write(AppExit::Success);
    }
}
