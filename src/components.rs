//! Game Components - ECS components for the HD-2D game

use bevy::prelude::*;

/// Player component marker
#[derive(Component)]
pub struct Player {
    pub speed: f32,
    pub health: i32,
    pub max_health: i32,
    pub facing: FacingDirection,
    pub is_moving: bool,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            speed: 150.0,
            health: 100,
            max_health: 100,
            facing: FacingDirection::Down,
            is_moving: false,
        }
    }
}

/// Direction the entity is facing
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FacingDirection {
    Up,
    Down,
    Left,
    Right,
}

/// Animation component for sprite animation
#[derive(Component)]
pub struct AnimationController {
    pub timer: Timer,
    pub frame_count: usize,
    pub current_frame: usize,
    pub row: usize, // Row in spritesheet for current animation
}

impl AnimationController {
    pub fn new(frame_count: usize, fps: f32) -> Self {
        Self {
            timer: Timer::from_seconds(1.0 / fps, TimerMode::Repeating),
            frame_count,
            current_frame: 0,
            row: 0,
        }
    }
}

/// Parallax layer for background depth effect
#[derive(Component)]
pub struct ParallaxLayer {
    pub depth: f32, // 0.0 = foreground, 1.0 = far background
    pub offset: Vec2,
}

/// Light source component for HD-2D lighting effects
#[derive(Component)]
pub struct LightSource {
    pub color: Color,
    pub intensity: f32,
    pub radius: f32,
    pub flicker: bool,
}

impl Default for LightSource {
    fn default() -> Self {
        Self {
            color: Color::srgb(1.0, 0.9, 0.7),
            intensity: 1.0,
            radius: 100.0,
            flicker: false,
        }
    }
}

/// Collider component for physics
#[derive(Component)]
pub struct Collider {
    pub size: Vec2,
    pub is_trigger: bool,
}

/// NPC component for non-player characters
#[derive(Component)]
pub struct NPC {
    pub name: String,
    pub dialogue: Vec<String>,
    pub current_dialogue_index: usize,
}

/// Tile component for map tiles
#[derive(Component)]
pub struct Tile {
    pub tile_type: TileType,
    pub walkable: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TileType {
    Grass,
    Stone,
    Water,
    Wood,
    Wall,
}

/// Camera marker component
#[derive(Component)]
pub struct MainCamera;

/// Depth layer for sorting sprites (HD-2D style)
#[derive(Component)]
pub struct DepthLayer(pub f32);

/// Interactive object component
#[derive(Component)]
pub struct Interactive {
    pub interaction_type: InteractionType,
    pub range: f32,
}

#[derive(Clone, Copy)]
pub enum InteractionType {
    Chest,
    Door,
    Sign,
    NpcTalk,
}

/// Shadow component for entities that cast shadows
#[derive(Component)]
pub struct CastsShadow {
    pub offset: Vec2,
    pub scale: Vec2,
}

impl Default for CastsShadow {
    fn default() -> Self {
        Self {
            offset: Vec2::new(0.0, -5.0),
            scale: Vec2::new(0.8, 0.3),
        }
    }
}
