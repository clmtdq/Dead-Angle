use bevy::prelude::*;
mod player;
use crate::player::PlayerPlugin;

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_camera)
        .add_plugins(PlayerPlugin)
        .run();
}
