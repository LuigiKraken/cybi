# Cybi

A dual-layer cellular automata game where players control bit-characters navigating through procedurally generated patterns. Cybi combines Conway's Game of Life mechanics with real-time multiplayer interaction across two overlapping dimensions.

![Language: Rust](https://img.shields.io/badge/language-Rust-orange)
![Status: Playable](https://img.shields.io/badge/status-Playable-green)

## Overview

Cybi features:
- **Two overlapping cellular automata grids** - a generative background layer and an active gameplay layer
- **Two-player local multiplayer** - compete or cooperate to survive
- **Conway's Game of Life mechanics** - watch complex patterns emerge and evolve
- **Terminal-based rendering** - works in any terminal emulator
- **Configurable rules** - customize cellular automata behavior via TOML
- **Pattern detection** - specific patterns spawn entities into the game
- **Time-based survival** - collect energy from the background or perish

## Prerequisites

Make sure you have Rust installed. If not, install it from [rustup.rs](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Quick Start

```bash
# Clone and navigate to the project (if needed)
cd cybi

# Run the game (builds automatically)
cargo run

# Or build and run the optimized release version
cargo build --release
./target/release/cybi
```

## How to Play

### Objective
Survive as long as possible by collecting energy from the background layer while avoiding enemies spawned in the active layer.

### Controls
- **Player 1**: `W` `A` `S` `D` - Move up, left, down, right
- **Player 2**: Arrow keys - Move up, left, down, right
- **Q** or **ESC** - Quit the game

### Game Mechanics
1. **Time Units**: Each player has a time counter that decreases every game cycle
2. **Energy Collection**: Move over glowing cells (`░`) in the background to gain time units
3. **Avoid Enemies**: Don't touch active entities (`█`) or you'll die instantly
4. **Cellular Automata**: Both layers evolve according to Conway's Game of Life rules
5. **Pattern Spawning**: When specific patterns form in the background, entities spawn in the active layer
6. **Game Over**: When both players die, the game ends

### Visual Guide
- `@` - Player 1 (Green)
- `$` - Player 2 (Blue)
- `░` - Background energy (Dark Grey) - **collect these!**
- `█` - Active enemy (Red) - **avoid these!**
- ` ` - Empty space

## Configuration

The game can be customized via `config.toml`:

```toml
[game]
grid_width = 80          # Width of the game grid
grid_height = 40         # Height of the game grid
target_fps = 10          # Game speed (cycles per second)
initial_time_units = 100 # Starting time for each player
time_unit_gain = 10      # Time gained when collecting energy

[generative_rules]
name = "Conway"
birth = [3]              # Neighbors needed for birth
survival = [2, 3]        # Neighbors needed for survival

[active_rules]
name = "Conway"
birth = [3]
survival = [2, 3]

[players]
player1_start = [10, 10]  # Player 1 starting position
player2_start = [70, 30]  # Player 2 starting position

# Optional: Define patterns to detect and spawn
[[spawn_patterns]]
name = "glider"
spawn_entity = "glider"
pattern = [
    [false, true, false],
    [false, false, true],
    [true, true, true]
]
```

To use a custom config file:
```bash
cargo run -- my_config.toml
```

## Project Structure

```
cybi/
├── Cargo.toml          # Project configuration and dependencies
├── config.toml         # Game configuration
├── design-guide.md     # Complete design specification
├── src/
│   ├── main.rs         # Entry point and game loop
│   ├── grid.rs         # Grid and Cell structures
│   ├── automata.rs     # Cellular automata rules engine
│   ├── character.rs    # Player bit-character implementation
│   ├── input.rs        # Keyboard input handling
│   ├── render.rs       # Terminal rendering system
│   ├── collision.rs    # Collision detection logic
│   ├── pattern.rs      # Pattern matching and spawning
│   └── config.rs       # Configuration file parsing
└── target/             # Build artifacts (gitignored)
```

## Development

### Build Commands
```bash
# Check for errors without building
cargo check

# Build in debug mode
cargo build

# Build optimized release version
cargo build --release

# Run tests
cargo test

# Run with clippy (linter)
cargo clippy

# Format code
cargo fmt
```

### Running Tests
The project includes comprehensive unit tests for all modules:
```bash
cargo test
```

All 29 tests should pass, covering:
- Grid operations and neighbor counting
- Cellular automata rule application
- Player movement and collision detection
- Pattern matching and spawning
- Configuration parsing and validation

## Sharing the Game

The release build creates a standalone executable:

```bash
# Build the release version
cargo build --release

# The executable is at:
./target/release/cybi

# You can copy this file and share it with others
# (Make sure they have the same OS architecture)
```

## Architecture

### Dual-Layer System
1. **Generative Dimension (Background)**
   - Runs Conway's Game of Life continuously
   - Acts as an energy source for players
   - Provides the "environment" that evolves

2. **Active Dimension (Gameplay)**
   - Also runs cellular automata rules
   - Contains spawned entities and players
   - Entities here are dangerous to players

### Game Loop (10 FPS default)
1. Handle player input (WASD + arrows)
2. Update generative grid (Conway's rules)
3. Detect patterns and spawn entities
4. Update active grid (Conway's rules)
5. Update players (movement, time, collisions)
6. Render both grids and HUD
7. Check win/loss conditions
8. Frame rate control

## Future Enhancements

Potential features for future development:
- [ ] Multiple cellular automata algorithms (Highlife, Seeds, etc.)
- [ ] Player abilities that affect the generative layer
- [ ] Score tracking and leaderboards
- [ ] Save/load game state
- [ ] Network multiplayer
- [ ] Graphical version using SDL2
- [ ] Power-ups and special items
- [ ] Different game modes (survival, versus, cooperative)

## Dependencies

- **crossterm** (0.27) - Terminal manipulation and input handling
- **serde** (1.0) - Serialization framework
- **toml** (0.8) - TOML configuration file parsing
- **rand** (0.8) - Random number generation

## Learning Resources

This project was built as a Rust learning exercise. See `design-guide.md` for:
- Detailed implementation phases
- Rust concepts used in each module
- Testing strategies
- Step-by-step building instructions

### Rust Resources
- [The Rust Book](https://doc.rust-lang.org/book/) - Official guide
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Learn by examples
- [Rustlings](https://github.com/rust-lang/rustlings/) - Small exercises

## License

This project is open source and available for learning and modification.

## Credits

Inspired by Conway's Game of Life and cellular automata theory.
