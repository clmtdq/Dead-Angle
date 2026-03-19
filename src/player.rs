use bevy::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::PrimitiveTopology;
use bevy::mesh::Indices;
use std::f32;

#[derive(Component)]
struct Player;

#[derive(Component, Default)]
struct PlayerMotion {
    last_dir: Vec2,
    last_pos: Vec2,
}

#[derive(Component)]
struct FovVisual;

// #[derive(Component)]
// struct Position {
//     x: f32,
//     y: f32,
// }

fn move_player(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player_data:  Single<(&mut Transform, &mut PlayerMotion), With<Player>>
) {
    let mut direction = Vec2::ZERO;
    let (mut transform, mut motion) = player_data.into_inner();

    if input.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if input.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if input.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if input.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }

    if direction != Vec2::ZERO {
        let dir = direction.normalize();
        motion.last_dir = dir;
        let speed = 300.0;
        let delta = dir * speed * time.delta_secs();
        transform.translation.x += delta.x;
        transform.translation.y += delta.y;
        motion.last_pos = transform.translation.truncate();
    }
}

fn player_fov(    player_data: Single<(&Transform, &PlayerMotion), With<Player>>,
    fov_query: Single<&Mesh2d, With<FovVisual>>,
    mut meshes: ResMut<Assets<Mesh>>,)
    {
    let (transform, motion) = player_data.into_inner();
    let r = 200.0; // c la distance de vision
    let ang = 120.0; // angle d'ouverture
    let player_center = transform.translation.truncate();

    /*
    on a besoin de l’angle “demi-ouverture” qui est:
    α=ϕ/2 où ϕ est l'angle d'ouverture.
    Car si on voit 120° alors on verra en vérité de -60 à +60
    */
    let alpha = ang/2.0;
    let alpha_rad = (alpha*f32::consts::PI)/180.0; // alpha radiant
    let f = motion.last_dir;
    let epsilon = 1e-6;
    if f.length_squared() > epsilon {
        let central_angle = f.y.atan2(f.x);
        let born_min = central_angle - alpha_rad;
        let born_max = central_angle + alpha_rad;
        let n = 32;

        let mut intermediate_angles = Vec::new();
        let mut borders_points = Vec::new();
        for i in 0..=n {
            let t = i as f32/n as f32;
            let theta = born_min + t * (born_max - born_min);
            intermediate_angles.push(theta);
            let dir = Vec2::new(theta.cos(), theta.sin());
            let q = player_center + dir * r;
            borders_points.push(q);
        }

        let mut vertices: Vec<Vec2> = Vec::new();
        vertices.push(player_center);
        vertices.extend(borders_points.iter().copied());

        let mut indices: Vec<u32> = Vec::new();
        for i in 1..(vertices.len() - 1) {
            indices.push(0);
            indices.push(i as u32);
            indices.push((i + 1) as u32);
        }
        let mesh2d = fov_query.into_inner();
        let Some(mesh) = meshes.get_mut(&mesh2d.0) else {
            return;
        };

        let positions: Vec<[f32; 3]> = vertices
            .iter()
            .map(|v| [v.x, v.y, 0.0])
            .collect();

        let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
        let uvs = vec![[0.0, 0.0]; positions.len()];

        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_indices(Indices::U32(indices));
        // for w in borders_points.windows(2) {
        //     gizmos.line(w[0].extend(0.0), w[1].extend(0.0), Color::srgb(1.0, 0.85, 0.2));
        // }
        // if let (Some(first), Some(last)) = (borders_points.first(), borders_points.last()) {
        //     gizmos.line(player_center.extend(0.0), first.extend(0.0), Color::srgb(1.0, 1.0, 1.0));
        //     gizmos.line(player_center.extend(0.0), last.extend(0.0), Color::srgb(1.0, 1.0, 1.0));
        // }
    }
}


fn setup(mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>) 
    {
    let player_texture: Handle<Image> = asset_server.load("player.png");
        let mesh_handle = meshes.add(Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    ));

    let mat_handle = materials.add(ColorMaterial::from(Color::srgba(1.0, 0.9, 0.2, 0.22)));

    commands.spawn((
        Mesh2d(mesh_handle.clone()),
        MeshMaterial2d(mat_handle),
        Transform::from_xyz(0.0, 0.0, 0.0), // derrière
        FovVisual,
    ));
    commands.spawn((
        // Text2d::new("."),
        // TextFont {
        //     font_size: 40.0,
        //     font: default(),
        //     ..default()
        // },
        // TextColor(Color::WHITE),
        // Transform::from_translation(Vec3::ZERO),
        Sprite {
            image: player_texture,
            custom_size: Some(Vec2::new(32.0, 32.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 1.0),
        Player,
        PlayerMotion {
            last_dir: Vec2::NEG_X,
            last_pos: Vec2::ZERO,
        },
    ));
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(Update, move_player)
            .add_systems(Update, player_fov);
    }
}