//! Sprite utilities and procedural sprite generation
//! For HD-2D style games, sprites are the core visual element

use bevy::prelude::*;

/// Sprite sheet configuration
pub struct SpriteSheetConfig {
    pub tile_size: Vec2,
    pub columns: usize,
    pub rows: usize,
}

impl SpriteSheetConfig {
    pub fn new(tile_width: f32, tile_height: f32, columns: usize, rows: usize) -> Self {
        Self {
            tile_size: Vec2::new(tile_width, tile_height),
            columns,
            rows,
        }
    }
}

/// Create a texture atlas layout for sprite sheets
pub fn create_sprite_atlas(
    texture_atlases: &mut ResMut<Assets<TextureAtlasLayout>>,
    config: &SpriteSheetConfig,
) -> Handle<TextureAtlasLayout> {
    let layout = TextureAtlasLayout::from_grid(
        UVec2::new(config.tile_size.x as u32, config.tile_size.y as u32),
        config.columns as u32,
        config.rows as u32,
        None,
        None,
    );
    texture_atlases.add(layout)
}

/// Animation frames for different character states
#[derive(Clone)]
pub struct AnimationFrames {
    pub idle_down: Vec<usize>,
    pub idle_up: Vec<usize>,
    pub idle_left: Vec<usize>,
    pub idle_right: Vec<usize>,
    pub walk_down: Vec<usize>,
    pub walk_up: Vec<usize>,
    pub walk_left: Vec<usize>,
    pub walk_right: Vec<usize>,
}

impl Default for AnimationFrames {
    fn default() -> Self {
        Self {
            idle_down: vec![0],
            idle_up: vec![4],
            idle_left: vec![8],
            idle_right: vec![12],
            walk_down: vec![0, 1, 2, 3],
            walk_up: vec![4, 5, 6, 7],
            walk_left: vec![8, 9, 10, 11],
            walk_right: vec![12, 13, 14, 15],
        }
    }
}

/// Particle effect types for HD-2D atmosphere
#[derive(Clone, Copy)]
pub enum ParticleType {
    Dust,
    Sparkle,
    Leaf,
    Rain,
    Snow,
    Fire,
}

/// Configuration for particle effects
pub struct ParticleConfig {
    pub particle_type: ParticleType,
    pub spawn_rate: f32,
    pub lifetime: f32,
    pub color: Color,
    pub size: Vec2,
    pub velocity: Vec2,
    pub gravity: f32,
}

impl ParticleConfig {
    pub fn dust() -> Self {
        Self {
            particle_type: ParticleType::Dust,
            spawn_rate: 5.0,
            lifetime: 2.0,
            color: Color::srgba(0.8, 0.7, 0.6, 0.5),
            size: Vec2::new(4.0, 4.0),
            velocity: Vec2::new(0.0, 10.0),
            gravity: -5.0,
        }
    }
    
    pub fn sparkle() -> Self {
        Self {
            particle_type: ParticleType::Sparkle,
            spawn_rate: 3.0,
            lifetime: 1.5,
            color: Color::srgba(1.0, 1.0, 0.8, 0.8),
            size: Vec2::new(2.0, 2.0),
            velocity: Vec2::new(0.0, 20.0),
            gravity: 0.0,
        }
    }
    
    pub fn leaves() -> Self {
        Self {
            particle_type: ParticleType::Leaf,
            spawn_rate: 2.0,
            lifetime: 5.0,
            color: Color::srgba(0.4, 0.6, 0.2, 0.8),
            size: Vec2::new(8.0, 8.0),
            velocity: Vec2::new(-20.0, -10.0),
            gravity: -2.0,
        }
    }
}

/// Color palette for HD-2D style
pub struct HD2DPalette;

impl HD2DPalette {
    // Warm lighting colors
    pub fn warm_light() -> Color {
        Color::srgb(1.0, 0.9, 0.7)
    }
    
    pub fn candle_light() -> Color {
        Color::srgb(1.0, 0.7, 0.4)
    }
    
    // Cool lighting colors
    pub fn moonlight() -> Color {
        Color::srgb(0.7, 0.8, 1.0)
    }
    
    pub fn magic_blue() -> Color {
        Color::srgb(0.4, 0.6, 1.0)
    }
    
    // Atmospheric colors
    pub fn morning_fog() -> Color {
        Color::srgba(0.9, 0.9, 0.95, 0.3)
    }
    
    pub fn sunset_orange() -> Color {
        Color::srgb(1.0, 0.5, 0.3)
    }
    
    pub fn night_blue() -> Color {
        Color::srgb(0.1, 0.1, 0.3)
    }
    
    // Environment colors
    pub fn grass_green() -> Color {
        Color::srgb(0.3, 0.5, 0.2)
    }
    
    pub fn stone_gray() -> Color {
        Color::srgb(0.5, 0.5, 0.55)
    }
    
    pub fn wood_brown() -> Color {
        Color::srgb(0.4, 0.25, 0.1)
    }
    
    pub fn water_blue() -> Color {
        Color::srgba(0.2, 0.4, 0.8, 0.7)
    }
}

/// Helper to create depth-sorted sprite bundles (HD-2D style)
pub fn create_depth_sorted_sprite(
    color: Color,
    size: Vec2,
    position: Vec3,
) -> (Sprite, Transform) {
    // Z is calculated based on Y position for depth sorting
    let z = position.z - position.y * 0.001;
    
    (
        Sprite {
            color,
            custom_size: Some(size),
            ..default()
        },
        Transform::from_xyz(position.x, position.y, z),
    )
}
