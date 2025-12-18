//! HD-2D Pixel Game
//! A retro-style pixel art game with modern lighting and effects

mod components;
mod systems;
mod resources;
mod sprites;

use bevy::prelude::*;
use components::*;
use systems::*;
use resources::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "HD-2D Pixel Adventure".to_string(),
                    resolution: (1280.0, 720.0).into(),
                    resizable: true,
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest())) // Pixel-perfect rendering
        .insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.15)))
        .insert_resource(GameState::default())
        .add_systems(Startup, (
            setup_camera,
            setup_world,
            setup_player,
            setup_lighting,
        ))
        .add_systems(Update, (
            player_movement,
            player_animation,
            camera_follow,
            parallax_scrolling,
            update_lighting,
            handle_collisions,
        ))
        .run();
}
