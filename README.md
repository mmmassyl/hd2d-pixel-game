# HD-2D Pixel Adventure

A retro-style pixel art game built with Rust and Bevy, featuring HD-2D visual effects inspired by games like Octopath Traveler.

## Features

- **HD-2D Visual Style**: Combines 2D pixel art with modern effects
  - Parallax scrolling backgrounds for depth
  - Dynamic lighting with flickering effects
  - Depth-based sprite sorting
  - Atmospheric particle effects

- **Game Systems**:
  - Smooth player movement with WASD/Arrow keys
  - Camera follow with smooth interpolation
  - Collision detection system
  - Day/night cycle (configurable speed)
  - Animation system for sprites

## Controls

| Key | Action |
|-----|--------|
| W / ↑ | Move Up |
| S / ↓ | Move Down |
| A / ← | Move Left |
| D / → | Move Right |

## Requirements

- Rust 1.70 or later
- Cargo (comes with Rust)

## Building and Running

### Development Build (Fast compilation)

```bash
cargo run
```

### Release Build (Optimized performance)

```bash
cargo run --release
```

## Project Structure

```
src/
├── main.rs          # Application entry point and plugin setup
├── components.rs    # ECS components (Player, Tile, Light, etc.)
├── systems.rs       # Game systems (movement, rendering, physics)
├── resources.rs     # Shared game state and configuration
└── sprites.rs       # Sprite utilities and HD-2D helpers
```

## Customization

### Adjusting Visual Settings

Edit `resources.rs` to modify:
- `GameState::day_night_cycle_speed` - Speed of time progression
- `LightingConfig` - Ambient light and shadow settings
- `GameConfig` - Tile size and map dimensions

### Adding New Content

1. **New tiles**: Add variants to `TileType` in `components.rs`
2. **New NPCs**: Use the `NPC` component with dialogue
3. **New lights**: Spawn entities with `LightSource` component
4. **New animations**: Configure `AnimationController` with frame data

## HD-2D Style Tips

The HD-2D visual style combines:
1. **Pixel art sprites** rendered with nearest-neighbor filtering
2. **Depth layering** using Z-coordinates based on Y position
3. **Parallax backgrounds** that move at different speeds
4. **Dynamic lighting** with glow effects and flickering
5. **Atmospheric effects** like particles and color grading

## Future Enhancements

- [ ] Sprite sheet loading from image files
- [ ] Tiled map import
- [ ] Dialogue system
- [ ] Inventory system
- [ ] Save/Load functionality
- [ ] Sound effects and music
- [ ] Shader-based bloom effect
- [ ] Water reflection effects

## License

MIT License - Feel free to use this as a base for your own HD-2D games!
