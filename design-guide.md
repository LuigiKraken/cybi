# Cybi Design Guide

## Overview
Cybi is a dual-layer cellular automata game where players control bit-characters navigating through procedurally generated patterns. The game combines Conway's Game of Life mechanics with real-time player interaction across two overlapping dimensions.

---

## 1. Core Concepts

### 1.1 The Two Dimensions

**Generative Dimension (Background Layer)**
- A 2D grid running Conway's Game of Life (or similar cellular automata)
- Continuously evolves based on cellular automata rules
- When specific patterns emerge, they spawn entities into the active dimension
- Provides "energy" (time units) to player characters when touched
- Configurable algorithm via config file

**Active Dimension (Gameplay Layer)**
- A 2D grid tracking player bit-characters and spawned entities
- Also runs cellular automata rules (starts blank except for players)
- Contains player-controlled characters and AI-spawned entities
- Touching active cells (non-player entities) causes death
- Each cell can have custom attributes

### 1.2 Bit-Characters (Player Entities)

**Core Attributes:**
- `position: (x, y)` - Current grid coordinates
- `time_units: i32` - Survival timer (decreases by 1 each game cycle)
- `is_alive: bool` - Life state
- `player_id: u8` - Which player controls this character (1 or 2)

**Extensible Design:**
- Bit-characters should be implemented as structs with additional attributes
- Support for custom behaviors and abilities
- Can affect the generative layer through special actions
- Configurable key bindings for special abilities

**Death Conditions:**
- Time units reach 0
- Collision with active entities in the active dimension

**Survival Mechanics:**
- Gain time units by touching "on" cells in the generative dimension
- Must constantly move to collect energy

---

## 2. System Architecture

### 2.1 Core Data Structures

```rust
// Grid representation
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Vec<Cell>>,
}

// Each cell can have attributes
struct Cell {
    is_alive: bool,
    attributes: HashMap<String, Value>, // Extensible attributes
}

// Player character
struct BitCharacter {
    position: (usize, usize),
    time_units: i32,
    is_alive: bool,
    player_id: u8,
    // Extensible for future abilities
}

// Game state
struct GameState {
    generative_grid: Grid,
    active_grid: Grid,
    players: Vec<BitCharacter>,
    game_cycle: u64,
    config: GameConfig,
}

// Configuration loaded from file
struct GameConfig {
    grid_width: usize,
    grid_height: usize,
    generative_rules: CellularAutomataRules,
    active_rules: CellularAutomataRules,
    spawn_patterns: Vec<Pattern>,
    initial_time_units: i32,
    time_unit_gain: i32,
}
```

### 2.2 Game Loop

```
Initialize:
1. Load configuration from config file
2. Create two grids (generative and active)
3. Spawn player bit-characters at starting positions
4. Initialize display

Main Loop (runs every frame):
1. Handle Input
   - Player 1: W/A/S/D for movement
   - Player 2: Arrow keys for movement
   - Future: Custom key bindings for abilities

2. Update Generative Dimension
   - Apply cellular automata rules
   - Detect pattern formations
   - Spawn entities to active dimension when patterns match

3. Update Active Dimension
   - Apply cellular automata rules
   - Move spawned entities

4. Update Players
   - Apply movement commands
   - Decrease time units by 1
   - Check collisions with generative grid (gain time units)
   - Check collisions with active grid entities (death)
   - Remove dead players

5. Render
   - Draw generative grid (background)
   - Draw active grid entities (overlay)
   - Draw player bit-characters (overlay)
   - Display HUD (time units, player status)

6. Check Win/Loss Conditions
   - Both players dead = game over
   - Optionally: score tracking, survival time

7. Sleep/Frame Rate Control
   - Target: 10-60 FPS (configurable)
```

### 2.3 Cellular Automata Rules

**Conway's Game of Life (Default for Generative):**
```
Rules:
1. Any live cell with 2-3 live neighbors survives
2. Any dead cell with exactly 3 live neighbors becomes alive
3. All other cells die or stay dead
```

**Configurable Rule Format (in config file):**
```toml
[generative_rules]
name = "Conway"
birth = [3]        # Neighbors needed for dead cell to become alive
survival = [2, 3]  # Neighbors needed for live cell to survive
```

---

## 3. Implementation Phases

### Phase 1: Core Grid System
- [ ] Implement Grid struct with 2D vector
- [ ] Implement Cell struct with alive state
- [ ] Create functions to initialize grids
- [ ] Implement neighbor counting function
- [ ] Implement Conway's Game of Life rules

**Rust Concepts Used:**
- `Vec<Vec<T>>`: 2D vector (vector of vectors) for grid storage
- `struct`: Custom data types
- `impl`: Adding methods to structs
- `&mut self`: Mutable reference to self for modifying struct data

### Phase 2: Player Characters
- [ ] Implement BitCharacter struct
- [ ] Add player spawning at initial positions
- [ ] Implement time unit tracking and decrement
- [ ] Implement death detection (time_units <= 0)

**Rust Concepts Used:**
- `Option<T>`: Representing optional values (Some/None)
- Pattern matching with `match`
- Borrowing and ownership rules

### Phase 3: Input and Movement
- [ ] Set up input handling library (crossterm or similar)
- [ ] Implement WASD movement for Player 1
- [ ] Implement arrow key movement for Player 2
- [ ] Validate movement (stay within grid bounds)

**Rust Concepts Used:**
- External crates (`crossterm` for terminal input)
- `match` for key pattern matching
- Bounds checking with `if` statements

### Phase 4: Collision Detection
- [ ] Detect player collision with generative "on" cells
- [ ] Add time units when collision occurs
- [ ] Detect player collision with active entities
- [ ] Trigger death on active entity collision

**Rust Concepts Used:**
- Tuple indexing for coordinates: `player.position.0` for x
- Boolean logic and conditions
- Mutable borrowing for state changes

### Phase 5: Display/Rendering
- [ ] Implement terminal-based rendering (using `crossterm` or `termion`)
- [ ] Draw generative grid with specific characters/colors
- [ ] Overlay active grid with different characters
- [ ] Display player characters distinctly
- [ ] Show HUD with player stats

**Rust Concepts Used:**
- String formatting with `format!` macro
- ANSI color codes or crate-provided colors
- Iterating over grids with `for` loops

### Phase 6: Pattern Detection and Spawning
- [ ] Define pattern matching system (e.g., glider, blinker)
- [ ] Scan generative grid for patterns each cycle
- [ ] Spawn entities to active grid when pattern detected
- [ ] Make spawned entities move/behave based on cellular automata

**Rust Concepts Used:**
- `Vec<Pattern>`: Collection of patterns
- Nested loops for pattern matching
- Struct methods for pattern detection

### Phase 7: Configuration System
- [ ] Create TOML config file format
- [ ] Use `serde` and `toml` crates to load config
- [ ] Make cellular automata rules configurable
- [ ] Make grid size, time units, spawn rules configurable

**Rust Concepts Used:**
- External crates: `serde`, `toml`
- Derive macros: `#[derive(Deserialize)]`
- File I/O with `std::fs`
- Error handling with `Result<T, E>`

### Phase 8: Game Loop and Timing
- [ ] Implement main game loop
- [ ] Add frame rate control (target FPS)
- [ ] Add game cycle counter
- [ ] Implement win/loss detection

**Rust Concepts Used:**
- `loop` keyword for infinite loops
- `std::time::Duration` and `std::thread::sleep` for timing
- `break` to exit loops

---

## 4. Technical Requirements

### 4.1 Dependencies (add to Cargo.toml)
```toml
[dependencies]
crossterm = "0.27"      # Terminal manipulation and input
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"            # Config file parsing
rand = "0.8"            # Random number generation
```

### 4.2 Recommended Module Structure
```
src/
├── main.rs              # Entry point, game loop
├── grid.rs              # Grid and Cell structures
├── character.rs         # BitCharacter implementation
├── automata.rs          # Cellular automata rules
├── input.rs             # Keyboard input handling
├── render.rs            # Terminal rendering
├── pattern.rs           # Pattern detection
├── config.rs            # Configuration loading
└── collision.rs         # Collision detection logic
```

### 4.3 Configuration File Format (config.toml)
```toml
[game]
grid_width = 80
grid_height = 40
target_fps = 10
initial_time_units = 100
time_unit_gain = 10

[generative_rules]
name = "Conway"
birth = [3]
survival = [2, 3]

[active_rules]
name = "Conway"
birth = [3]
survival = [2, 3]

[[spawn_patterns]]
name = "glider"
pattern = [
    [0, 1, 0],
    [0, 0, 1],
    [1, 1, 1]
]
spawn_entity = "enemy"

[players]
player1_start = [10, 10]
player2_start = [70, 30]
```

---

## 5. Rendering Specifications

### 5.1 Visual Representation
- **Generative Grid (Background):**
  - Alive cell: `░` (light shade) or `.` (dim color)
  - Dead cell: ` ` (space)

- **Active Grid (Overlay):**
  - Alive cell/Entity: `█` (full block) or `#` (bright color)
  - Dead cell: Transparent (don't draw)

- **Player Characters:**
  - Player 1: `@` (green or color 1)
  - Player 2: `$` (blue or color 2)

### 5.2 HUD Display
```
╔═══════════════════════════════════════════╗
║ CYBI - Dual Layer Cellular Game          ║
║ P1: [@] Time: 85  |  P2: [$] Time: 72   ║
║ Cycle: 1234                               ║
╚═══════════════════════════════════════════╝

[Grid Display Area]

╔═══════════════════════════════════════════╗
║ Controls: P1: WASD | P2: Arrows          ║
║ Goal: Collect energy from background     ║
╚═══════════════════════════════════════════╝
```

---

## 6. Key Rust Concepts for Beginners

### 6.1 Ownership and Borrowing
- Each value has one owner
- Use `&` for immutable borrows (read-only)
- Use `&mut` for mutable borrows (read-write)
- Only one mutable borrow at a time

### 6.2 Common Patterns
```rust
// Creating a vector
let mut vec = Vec::new();
vec.push(item);

// Iterating
for item in &vec {
    // Read-only access
}

for item in &mut vec {
    // Can modify items
}

// Pattern matching
match result {
    Some(value) => { /* use value */ },
    None => { /* handle missing */ },
}

// Error handling
match File::open("config.toml") {
    Ok(file) => { /* use file */ },
    Err(error) => { /* handle error */ },
}
```

### 6.3 Project Structure Commands
```bash
# Create new module file
touch src/grid.rs

# In main.rs, declare module
mod grid;

# Use items from module
use crate::grid::Grid;
```

---

## 7. Testing and Validation

### 7.1 Unit Tests
Each module should have tests:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_creation() {
        let grid = Grid::new(10, 10);
        assert_eq!(grid.width, 10);
    }

    #[test]
    fn test_conway_rules() {
        // Test cellular automata logic
    }
}
```

### 7.2 Manual Testing Checklist
- [ ] Grid initializes correctly
- [ ] Both players can move independently
- [ ] Time units decrease each cycle
- [ ] Collecting energy increases time units
- [ ] Collision with active entities causes death
- [ ] Generative grid evolves per Conway's rules
- [ ] Active grid evolves per its rules
- [ ] Game ends when both players die
- [ ] Config file loads successfully

---

## 8. Build and Run Instructions

### 8.1 Development
```bash
# Build and run with debug info
cargo run

# Run with specific config
cargo run -- --config custom_config.toml

# Run tests
cargo test

# Check for errors without building
cargo check
```

### 8.2 Release Build (for sharing)
```bash
# Build optimized executable
cargo build --release

# Executable location
./target/release/cybi

# The executable can be shared and run independently
```

### 8.3 Distribution
The compiled binary in `target/release/cybi` is a standalone executable that can be shared with others (as long as they have the same OS architecture).

---

## 9. Future Enhancements

### 9.1 Planned Features
- [ ] Custom key bindings for abilities
- [ ] Multiple cellular automata algorithms (Highlife, Seeds, etc.)
- [ ] Power-ups spawned from patterns
- [ ] Score system and leaderboard
- [ ] Save/load game state
- [ ] Network multiplayer
- [ ] Graphical version (using SDL2 or similar)

### 9.2 Advanced Mechanics
- [ ] Player abilities that affect generative layer
- [ ] Multiple spawn pattern types
- [ ] Progressive difficulty (faster automata updates)
- [ ] Different game modes (survival, versus, cooperative)

---

## 10. Success Criteria

The implementation is complete when:
1. ✅ Two grids run simultaneously with cellular automata
2. ✅ Two players can move independently (WASD and arrows)
3. ✅ Players have time units that decrease each cycle
4. ✅ Touching generative "on" cells grants time units
5. ✅ Touching active entities causes death
6. ✅ Both grids are rendered overlapping each other
7. ✅ Config file controls game parameters
8. ✅ Game compiles to a working executable
9. ✅ Can be played and tested in terminal
10. ✅ Executable can be shared with others

---

## 11. Implementation Notes

- Start simple: Get basic grid and Conway's Life working first
- Use `println!` debugging liberally while learning Rust
- Run `cargo clippy` to get helpful suggestions
- Read compiler error messages carefully - Rust's compiler is very helpful
- Test each phase independently before moving to the next
- Keep the config file format simple initially
- Use the terminal for rendering initially (can upgrade to graphics later)

---

## Appendix: Quick Rust Reference

### Variable Declaration
```rust
let x = 5;           // Immutable
let mut y = 10;      // Mutable
const MAX: i32 = 100; // Constant
```

### Functions
```rust
fn function_name(param: Type) -> ReturnType {
    // code
    return_value
}
```

### Structs
```rust
struct Name {
    field: Type,
}

impl Name {
    fn new() -> Self {
        Name { field: value }
    }

    fn method(&self) {
        // self is the instance
    }
}
```

### Vectors
```rust
let mut v = Vec::new();
let v = vec![1, 2, 3];
v.push(4);
let item = v[0];
```

### Error Handling
```rust
fn might_fail() -> Result<String, Error> {
    Ok("success".to_string())
}

// Usage
match might_fail() {
    Ok(val) => println!("{}", val),
    Err(e) => println!("Error: {}", e),
}
```

This guide provides a complete roadmap for building Cybi as a terminal-based, executable Rust game.