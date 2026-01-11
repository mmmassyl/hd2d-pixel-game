//! Game Systems - ECS systems for game logic

use bevy::prelude::*;
use bevy::audio::AudioSink;
use crate::components::*;
use crate::resources::*;
// audio playback intentionally omitted to avoid API mismatches; handles are loaded

// UI marker components
#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub enum MenuButton {
    Play,
    Settings,
    Credits,
}

// Minimap marker components
#[derive(Component)]
pub struct MinimapRoot;

#[derive(Component)]
pub struct MinimapPlayer;

// Sound control button components
#[derive(Component)]
pub enum SoundButton {
    Mute,
    VolumeDown,
}

// Music marker component
#[derive(Component)]
pub struct Music;

/// Setup the main camera with HD-2D style configuration
pub fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2dBundle {
            transform: Transform::from_xyz(0.0, 0.0, 1000.0),
            ..default()
        },
        MainCamera,
    ));
}

/// Setup audio handles and current music resource
pub fn setup_audio(mut commands: Commands, asset_server: Res<AssetServer>) {
    let audio_handles = AudioHandles {
        menu_music: asset_server.load("audio/menu.ogg"),
        game_music: asset_server.load("audio/game.ogg"),
        step_sfx: asset_server.load("audio/step.wav"),
    };
    commands.insert_resource(audio_handles);
    commands.insert_resource(CurrentMusic::default());
    commands.insert_resource(PreviousMode::default());
}

/// Setup the game world with parallax backgrounds and tiles
pub fn setup_world(
    mut commands: &mut Commands,
    asset_server: &Res<AssetServer>,
) {
    // Create background layers for parallax effect (HD-2D depth)
    let config = GameConfig::default();
    
    // Far background - mountains/sky
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.2, 0.3, 0.5),
                custom_size: Some(Vec2::new(2000.0, 1000.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 200.0, -100.0),
            ..default()
        },
        ParallaxLayer {
            depth: 0.9,
            offset: Vec2::ZERO,
        },
    ));
    
    // Mid background - hills/trees
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.15, 0.4, 0.2),
                custom_size: Some(Vec2::new(2000.0, 400.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, -50.0),
            ..default()
        },
        ParallaxLayer {
            depth: 0.5,
            offset: Vec2::ZERO,
        },
    ));
    
    // Generate ground tiles using GameConfig map size
    let tile_size = config.tile_size;
    let half_w = config.map_width as i32 / 2;
    let half_h = config.map_height as i32 / 2;
    let colors = [
        Color::srgb(0.3, 0.5, 0.2),  // Grass
        Color::srgb(0.35, 0.55, 0.25), // Grass variant
    ];

    for x in -half_w..half_w {
        for y in -half_h..half_h {
            let color_idx = ((x + y) as usize).wrapping_rem(2);
            commands.spawn((
                SpriteBundle {
                    sprite: Sprite {
                        color: colors[color_idx],
                        custom_size: Some(Vec2::new(tile_size, tile_size)),
                        ..default()
                    },
                    transform: Transform::from_xyz(
                        x as f32 * tile_size,
                        y as f32 * tile_size,
                        0.0,
                    ),
                    ..default()
                },
                Tile {
                    tile_type: TileType::Grass,
                    walkable: true,
                },
            ));
        }
    }
    
    // Add some decorative elements (trees, rocks)
    spawn_environment_objects(&mut commands, &asset_server);
}

/// Spawn trees, rocks, and other environment objects
fn spawn_environment_objects(commands: &mut Commands, _asset_server: &Res<AssetServer>) {
    // Trees (represented as green rectangles for now)
    let tree_positions = [
        Vec2::new(-200.0, 50.0),
        Vec2::new(150.0, 80.0),
        Vec2::new(-100.0, -100.0),
        Vec2::new(250.0, -50.0),
        Vec2::new(-300.0, 20.0),
    ];
    
    for pos in tree_positions {
        // Tree trunk
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: Color::srgb(0.4, 0.25, 0.1),
                    custom_size: Some(Vec2::new(16.0, 40.0)),
                    ..default()
                },
                transform: Transform::from_xyz(pos.x, pos.y, 5.0),
                ..default()
            },
            Collider {
                size: Vec2::new(16.0, 40.0),
                is_trigger: false,
            },
            DepthLayer(pos.y),
        ));
        
        // Tree foliage
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: Color::srgb(0.1, 0.5, 0.15),
                    custom_size: Some(Vec2::new(64.0, 64.0)),
                    ..default()
                },
                transform: Transform::from_xyz(pos.x, pos.y + 45.0, 6.0),
                ..default()
            },
            DepthLayer(pos.y),
        ));
    }
    
    // Rocks
    let rock_positions = [
        Vec2::new(100.0, -150.0),
        Vec2::new(-250.0, -80.0),
        Vec2::new(300.0, 30.0),
    ];
    
    for pos in rock_positions {
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: Color::srgb(0.5, 0.5, 0.55),
                    custom_size: Some(Vec2::new(32.0, 24.0)),
                    ..default()
                },
                transform: Transform::from_xyz(pos.x, pos.y, 4.0),
                ..default()
            },
            Collider {
                size: Vec2::new(32.0, 24.0),
                is_trigger: false,
            },
            DepthLayer(pos.y),
        ));
    }
}

/// Setup the player character
pub fn setup_player(mut commands: Commands) {
    // Player shadow (HD-2D effect)
    let player_entity = commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgba(0.0, 0.0, 0.0, 0.3),
                custom_size: Some(Vec2::new(24.0, 8.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, -12.0, 9.0),
            ..default()
        },
    )).id();
    
    // Player character
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.8, 0.6, 0.4), // Skin tone placeholder
                custom_size: Some(Vec2::new(24.0, 32.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, 10.0),
            ..default()
        },
        Player::default(),
        AnimationController::new(4, 8.0),
        Collider {
            size: Vec2::new(20.0, 16.0),
            is_trigger: false,
        },
        CastsShadow::default(),
        DepthLayer(0.0),
    )).add_child(player_entity);
    
    // Player detail - hair/head
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgb(0.3, 0.2, 0.1),
                custom_size: Some(Vec2::new(20.0, 16.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 16.0, 11.0),
            ..default()
        },
    ));
}

/// Spawn the main menu UI (visible even if font assets are missing)
pub fn setup_menu(mut commands: Commands) {
    commands.spawn((NodeBundle::default(), MenuRoot)).with_children(|parent| {
        parent.spawn(NodeBundle::default()).with_children(|col| {
            col.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgb(0.1, 0.6, 0.1)),
                    ..default()
                },
                MenuButton::Play,
            )).with_children(|b| {
                b.spawn(TextBundle::from_section("PLAY", TextStyle { font_size: 32.0, color: Color::WHITE, ..default() }));
            });

            col.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgb(0.1, 0.1, 0.6)),
                    ..default()
                },
                MenuButton::Settings,
            )).with_children(|b| {
                b.spawn(TextBundle::from_section("SETTINGS", TextStyle { font_size: 24.0, color: Color::WHITE, ..default() }));
            });

            col.spawn((
                ButtonBundle {
                    style: Style {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        ..default()
                    },
                    background_color: BackgroundColor(Color::srgb(0.6, 0.1, 0.1)),
                    ..default()
                },
                MenuButton::Credits,
            )).with_children(|b| {
                b.spawn(TextBundle::from_section("CREDITS", TextStyle { font_size: 24.0, color: Color::WHITE, ..default() }));
            });
        });
    });
}

/// Handle menu button interactions
pub fn menu_button_system(
    mut interaction_query: Query<(&Interaction, &MenuButton, Entity), (Changed<Interaction>, With<Button>)>,
    mut commands: Commands,
    mut game_state: ResMut<GameState>,
    _audio_handles: Option<Res<AudioHandles>>,
    menu_root_query: Query<Entity, With<MenuRoot>>,
) {
    for (interaction, menu_btn, _entity) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match menu_btn {
                MenuButton::Play => {
                    game_state.mode = AppMode::Playing;
                }
                MenuButton::Settings => {
                    // For now just toggle paused state as a placeholder
                    game_state.is_paused = !game_state.is_paused;
                }
                MenuButton::Credits => {
                    info!("Credits: Created by HD-2D team (placeholder)");
                }
            }

            // Remove menu UI
            for root in menu_root_query.iter() {
                commands.entity(root).despawn_recursive();
            }

            // Optionally play click SFX if available (playback not started here)
        }
    }
}

/// Audio and mode state handling (plays game music on switch)
pub fn audio_state_system(
    mut commands: Commands,
    mut game_state: ResMut<GameState>,
    mut previous_mode: ResMut<PreviousMode>,
    audio_handles: Option<Res<AudioHandles>>,
    mut current_music: ResMut<CurrentMusic>,
    asset_server: Res<AssetServer>,
    audio: Res<bevy::audio::Audio>,
    mut audio_sinks: Query<&mut AudioSink>,
) {
    // Spawn world if entering playing mode
    if game_state.mode == AppMode::Playing && !game_state.world_loaded {
        setup_world(&mut commands, &asset_server);
        setup_minimap(commands);
        game_state.world_loaded = true;
    }

    // Handle music switching
    if game_state.mode != previous_mode.0 {
        // Stop current music
        if let Some(entity) = current_music.entity {
            commands.entity(entity).despawn();
        }

        // Play new music if not muted
        if !game_state.muted {
            if let Some(audio_handles) = &audio_handles {
                let music_handle = match game_state.mode {
                    AppMode::Menu => &audio_handles.menu_music,
                    AppMode::Playing => &audio_handles.game_music,
                };
                let entity = audio.play(music_handle.clone()).with_volume(game_state.volume).with_playback_rate(1.0).handle();
                current_music.entity = Some(entity);
            }
        }

        previous_mode.0 = game_state.mode;
    } else {
        // Update volume if changed
        if let Some(entity) = current_music.entity {
            if let Ok(mut sink) = audio_sinks.get_mut(entity) {
                sink.set_volume(game_state.volume);
            }
        }
    }
}

/// Setup lighting for HD-2D atmospheric effects
pub fn setup_lighting(mut commands: Commands) {
    // Ambient light overlay (will be modulated based on time of day)
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                custom_size: Some(Vec2::new(3000.0, 2000.0)),
                ..default()
            },
            transform: Transform::from_xyz(0.0, 0.0, 500.0),
            ..default()
        },
    ));
    
    // Point lights for atmosphere
    let light_positions = [
        (Vec2::new(-150.0, 0.0), Color::srgb(1.0, 0.8, 0.5)),
        (Vec2::new(200.0, -50.0), Color::srgb(0.8, 0.9, 1.0)),
    ];
    
    for (pos, color) in light_positions {
        // Light glow effect
        commands.spawn((
            SpriteBundle {
                sprite: Sprite {
                    color: color.with_alpha(0.2),
                    custom_size: Some(Vec2::new(150.0, 150.0)),
                    ..default()
                },
                transform: Transform::from_xyz(pos.x, pos.y, 100.0),
                ..default()
            },
            LightSource {
                color,
                intensity: 1.0,
                radius: 150.0,
                flicker: true,
            },
        ));
    }
}

/// Spawn a simple minimap UI (top-right) with a player indicator
pub fn setup_minimap(mut commands: Commands) {
    // Background minimap node (will be visible once playing)
    commands.spawn((
        NodeBundle {
            style: bevy::ui::Style {
                position_type: bevy::ui::PositionType::Absolute,
                top: Val::Px(10.0),
                right: Val::Px(10.0),
                width: Val::Px(160.0),
                height: Val::Px(160.0),
                ..default()
            },
            background_color: BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            ..default()
        },
        MinimapRoot,
    )).with_children(|parent| {
        // Player indicator
        parent.spawn((
            NodeBundle {
                style: bevy::ui::Style {
                    position_type: bevy::ui::PositionType::Absolute,
                    width: Val::Px(6.0),
                    height: Val::Px(6.0),
                    ..default()
                },
                background_color: BackgroundColor(Color::srgb(1.0, 0.0, 0.0)),
                ..default()
            },
            MinimapPlayer,
        ));
    });

    // Sound control buttons in top-left corner
    commands.spawn(NodeBundle {
        style: Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        ..default()
    }).with_children(|parent| {
        // Mute button
        parent.spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(40.0),
                    height: Val::Px(40.0),
                    margin: UiRect::all(Val::Px(5.0)),
                    ..default()
                },
                background_color: BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
                ..default()
            },
            SoundButton::Mute,
        ));

        // Volume down button
        parent.spawn((
            ButtonBundle {
                style: Style {
                    width: Val::Px(40.0),
                    height: Val::Px(40.0),
                    margin: UiRect::all(Val::Px(5.0)),
                    ..default()
                },
                background_color: BackgroundColor(Color::srgb(0.3, 0.3, 0.3)),
                    ..default()
            },
            SoundButton::VolumeDown,
        ));
    });
}

/// Update minimap player indicator to reflect player world position
pub fn update_minimap(
    config: Res<GameConfig>,
    player_query: Query<&Transform, With<Player>>,
    mut dot_query: Query<&mut Style, With<MinimapPlayer>>,
) {
    let Ok(player_tf) = player_query.get_single() else { return; };
    let Ok(mut style) = dot_query.get_single_mut() else { return; };

    // world bounds
    let total_w = config.map_width as f32 * config.tile_size;
    let total_h = config.map_height as f32 * config.tile_size;
    let half_w = total_w * 0.5;
    let half_h = total_h * 0.5;

    // Normalized position 0..1
    let nx = (player_tf.translation.x + half_w) / total_w;
    let ny = (player_tf.translation.y + half_h) / total_h;

    // Minimap size (matches setup_minimap size)
    let mm_w = 160.0_f32;
    let mm_h = 160.0_f32;

    let px = nx.clamp(0.0, 1.0) * mm_w;
    let py = (1.0 - ny.clamp(0.0, 1.0)) * mm_h;

    style.left = Val::Px(px - 3.0);
    style.top = Val::Px(py - 3.0);
}

/// Handle sound control button interactions
pub fn sound_button_system(
    mut interaction_query: Query<(&Interaction, &SoundButton), (Changed<Interaction>, With<Button>)>,
    mut game_state: ResMut<GameState>,
) {
    for (interaction, sound_btn) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match sound_btn {
                SoundButton::Mute => {
                    game_state.muted = !game_state.muted;
                    info!("Sound muted: {}", game_state.muted);
                }
                SoundButton::VolumeDown => {
                    if game_state.volume > 0.1 {
                        game_state.volume -= 0.1;
                    } else {
                        game_state.volume = 0.0;
                    }
                    info!("Volume: {:.1}", game_state.volume);
                }
            }
        }
    }
}

/// Handle player movement input
pub fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Player)>,
) {
    for (mut transform, mut player) in query.iter_mut() {
        let mut direction = Vec2::ZERO;
        
        if keyboard_input.pressed(KeyCode::KeyW) || keyboard_input.pressed(KeyCode::ArrowUp) {
            direction.y += 1.0;
            player.facing = FacingDirection::Up;
        }
        if keyboard_input.pressed(KeyCode::KeyS) || keyboard_input.pressed(KeyCode::ArrowDown) {
            direction.y -= 1.0;
            player.facing = FacingDirection::Down;
        }
        if keyboard_input.pressed(KeyCode::KeyA) || keyboard_input.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.0;
            player.facing = FacingDirection::Left;
        }
        if keyboard_input.pressed(KeyCode::KeyD) || keyboard_input.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
            player.facing = FacingDirection::Right;
        }
        
        player.is_moving = direction != Vec2::ZERO;
        
        if direction != Vec2::ZERO {
            direction = direction.normalize();
            transform.translation.x += direction.x * player.speed * time.delta_seconds();
            transform.translation.y += direction.y * player.speed * time.delta_seconds();
            
            // Update Z for depth sorting (HD-2D style)
            transform.translation.z = 10.0 - transform.translation.y * 0.001;
        }
    }
}

/// Animate the player sprite
pub fn player_animation(
    time: Res<Time>,
    mut query: Query<(&Player, &mut AnimationController, &mut Sprite)>,
    audio_handles: Option<Res<AudioHandles>>,
    game_state: Res<GameState>,
    audio: Res<bevy::audio::Audio>,
) {
    for (player, mut anim, mut sprite) in query.iter_mut() {
        if player.is_moving {
            anim.timer.tick(time.delta());
            
            if anim.timer.just_finished() {
                anim.current_frame = (anim.current_frame + 1) % anim.frame_count;
                
                // Simple bobbing animation
                let bob = (anim.current_frame as f32 * 0.5).sin() * 2.0;
                if let Some(ref mut size) = sprite.custom_size {
                    size.y = 32.0 + bob;
                }
                
                // Play step SFX
                if !game_state.muted {
                    if let Some(audio_handles) = &audio_handles {
                        audio.play(audio_handles.step_sfx.clone()).with_volume(game_state.volume * 0.5);
                    }
                }
            }
        }
        
        // Flip sprite based on facing direction
        sprite.flip_x = player.facing == FacingDirection::Left;
    }
}

/// Camera follows the player smoothly
pub fn camera_follow(
    time: Res<Time>,
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<&mut Transform, (With<MainCamera>, Without<Player>)>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    
    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return;
    };
    
    let target = Vec3::new(
        player_transform.translation.x,
        player_transform.translation.y + 50.0, // Slight offset up
        camera_transform.translation.z,
    );
    
    let smoothing = 5.0 * time.delta_seconds();
    camera_transform.translation = camera_transform.translation.lerp(target, smoothing);
}

/// Parallax scrolling effect for depth (HD-2D signature effect)
pub fn parallax_scrolling(
    camera_query: Query<&Transform, With<MainCamera>>,
    mut parallax_query: Query<(&mut Transform, &ParallaxLayer), Without<MainCamera>>,
) {
    let Ok(camera_transform) = camera_query.get_single() else {
        return;
    };
    
    for (mut transform, layer) in parallax_query.iter_mut() {
        let parallax_offset = Vec2::new(
            camera_transform.translation.x * (1.0 - layer.depth),
            camera_transform.translation.y * (1.0 - layer.depth) * 0.5,
        );
        
        transform.translation.x = layer.offset.x + parallax_offset.x;
        transform.translation.y = layer.offset.y + parallax_offset.y + 200.0 * layer.depth;
    }
}

/// Update lighting effects (flickering, day/night cycle)
pub fn update_lighting(
    time: Res<Time>,
    mut game_state: ResMut<GameState>,
    mut light_query: Query<(&mut Sprite, &LightSource)>,
) {
    // Update time of day
    game_state.time_of_day += game_state.day_night_cycle_speed * time.delta_seconds();
    if game_state.time_of_day >= 24.0 {
        game_state.time_of_day -= 24.0;
    }
    
    // Flicker effect for lights
    for (mut sprite, light) in light_query.iter_mut() {
        if light.flicker {
            let flicker = 1.0 + (time.elapsed_seconds() * 10.0).sin() * 0.1;
            let alpha = 0.2 * light.intensity * flicker;
            sprite.color = light.color.with_alpha(alpha);
        }
    }
}

/// Handle collisions between entities
pub fn handle_collisions(
    player_query: Query<&Transform, With<Player>>,
    collider_query: Query<(&Transform, &Collider), Without<Player>>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    
    let player_pos = player_transform.translation.truncate();
    let player_size = Vec2::new(20.0, 16.0);
    
    for (transform, collider) in collider_query.iter() {
        if collider.is_trigger {
            continue;
        }
        
        let collider_pos = transform.translation.truncate();
        
        // Simple AABB collision check
        let overlap_x = (player_pos.x - collider_pos.x).abs() < (player_size.x + collider.size.x) / 2.0;
        let overlap_y = (player_pos.y - collider_pos.y).abs() < (player_size.y + collider.size.y) / 2.0;
        
        if overlap_x && overlap_y {
            // Collision detected - could push player back or trigger events
            // For now, just logging would happen here
        }
    }
}
