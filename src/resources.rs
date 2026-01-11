//! Game Resources - Shared state and configuration

use bevy::prelude::*;

/// Main game state resource
#[derive(Resource)]
pub struct GameState {
    pub is_paused: bool,
    pub current_map: String,
    pub mode: AppMode,
    pub world_loaded: bool,
    pub volume: f32,
    pub muted: bool,
    pub time_of_day: f32, // 0.0 - 24.0 hours
    pub day_night_cycle_speed: f32,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            is_paused: false,
            current_map: "village".to_string(),
            mode: AppMode::Menu,
            world_loaded: false,
            volume: 1.0,
            muted: false,
            time_of_day: 12.0, // Noon
            day_night_cycle_speed: 0.1, // Hours per second
        }
    }
}

/// Application mode (menu vs playing)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppMode {
    Menu,
    Playing,
}

impl Default for AppMode {
    fn default() -> Self {
        AppMode::Menu
    }
}

/// Audio handles for music and SFX
#[derive(Resource)]
pub struct AudioHandles {
    pub menu_music: Handle<AudioSource>,
    pub game_music: Handle<AudioSource>,
    pub step_sfx: Handle<AudioSource>,
}

/// Current playing music entity
#[derive(Resource, Default)]
pub struct CurrentMusic {
    pub entity: Option<Entity>,
}

/// Previous app mode to detect changes
#[derive(Resource, Default)]
pub struct PreviousMode(pub AppMode);

/// Lighting configuration for HD-2D effects
#[derive(Resource)]
pub struct LightingConfig {
    pub ambient_color: Color,
    pub ambient_intensity: f32,
    pub sun_direction: Vec2,
    pub enable_shadows: bool,
    pub bloom_intensity: f32,
}

impl Default for LightingConfig {
    fn default() -> Self {
        Self {
            ambient_color: Color::srgb(0.4, 0.4, 0.5),
            ambient_intensity: 0.3,
            sun_direction: Vec2::new(-0.5, -1.0).normalize(),
            enable_shadows: true,
            bloom_intensity: 0.5,
        }
    }
}

/// Player input state
#[derive(Resource, Default)]
pub struct InputState {
    pub movement: Vec2,
    pub interact_pressed: bool,
    pub menu_pressed: bool,
}

/// Sprite sheet handles
#[derive(Resource)]
pub struct GameSprites {
    pub player_atlas: Handle<TextureAtlasLayout>,
    pub tiles_atlas: Handle<TextureAtlasLayout>,
    pub effects_atlas: Handle<TextureAtlasLayout>,
}

/// Game configuration
#[derive(Resource)]
pub struct GameConfig {
    pub tile_size: f32,
    pub map_width: u32,
    pub map_height: u32,
    pub camera_smoothing: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            tile_size: 16.0,
            map_width: 200,
            map_height: 200,
            camera_smoothing: 5.0,
        }
    }
}
