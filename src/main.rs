mod automata;
mod character;
mod collision;
mod config;
mod grid;
mod input;
mod pattern;
mod render;

use automata::update_grid;
use character::BitCharacter;
use collision::{handle_active_collision, handle_generative_collision};
use config::GameConfig;
use grid::Grid;
use input::{handle_input, PlayerAction};
use pattern::{detect_patterns, patterns, spawn_entities};
use render::Renderer;
use std::env;
use std::time::{Duration, Instant};

/// Main game state
struct GameState {
    generative_grid: Grid,
    active_grid: Grid,
    players: Vec<BitCharacter>,
    game_cycle: u64,
    config: GameConfig,
}

impl GameState {
    /// Create a new game state from configuration
    fn new(config: GameConfig) -> Self {
        let generative_grid = Grid::new(config.game.grid_width, config.game.grid_height);
        let active_grid = Grid::new(config.game.grid_width, config.game.grid_height);
        
        // Create players
        let player1 = BitCharacter::new(
            config.players.player1_start.0,
            config.players.player1_start.1,
            1,
            config.game.initial_time_units,
        );
        
        let player2 = BitCharacter::new(
            config.players.player2_start.0,
            config.players.player2_start.1,
            2,
            config.game.initial_time_units,
        );
        
        GameState {
            generative_grid,
            active_grid,
            players: vec![player1, player2],
            game_cycle: 0,
            config,
        }
    }

    /// Initialize the generative grid with a random seed
    fn initialize_generative_grid(&mut self) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        // Randomly populate 20% of the grid
        for y in 0..self.generative_grid.height {
            for x in 0..self.generative_grid.width {
                if rng.gen_bool(0.2) {
                    self.generative_grid.set(x, y, true);
                }
            }
        }
    }

    /// Update the game state for one cycle
    fn update(&mut self) {
        // 1. Update generative dimension (cellular automata)
        self.generative_grid = update_grid(&self.generative_grid, &self.config.generative_rules);
        
        // 2. Detect patterns and spawn entities (every 10 cycles to avoid spam)
        if self.game_cycle % 10 == 0 && !self.config.spawn_patterns.is_empty() {
            let detected = detect_patterns(&self.generative_grid, &self.config.spawn_patterns);
            spawn_entities(&mut self.active_grid, &detected);
        }
        
        // 3. Update lifespan-based entities (decrement and die if expired)
        self.active_grid.update_lifespans();
        
        // 4. Update active dimension (cellular automata) - only for cells without lifespans
        // Note: This allows temporary entities to not follow Conway's rules
        self.active_grid = update_grid(&self.active_grid, &self.config.active_rules);
        
        // 5. Update players
        for player in &mut self.players {
            if player.is_alive {
                // Decrease time units
                player.tick();
                
                // Check collisions with generative grid (gain time)
                handle_generative_collision(player, &self.generative_grid, self.config.game.time_unit_gain);
                
                // Check collisions with active grid (death)
                handle_active_collision(player, &self.active_grid);
            }
        }
        
        // 6. Increment game cycle
        self.game_cycle += 1;
    }

    /// Handle player action
    fn handle_player_action(&mut self, action: PlayerAction) {
        match action {
            PlayerAction::Move(player_id, direction) => {
                if let Some(player) = self.players.iter_mut().find(|p| p.player_id == player_id) {
                    let (dx, dy) = direction.to_delta();
                    player.move_by(
                        dx,
                        dy,
                        self.config.game.grid_width,
                        self.config.game.grid_height,
                    );
                }
            }
            _ => {}
        }
    }

    /// Check if the game is over (all players dead)
    fn is_game_over(&self) -> bool {
        self.players.iter().all(|p| !p.is_alive)
    }
}

/// Main game loop
fn run_game(config: GameConfig) -> std::io::Result<()> {
    let mut renderer = Renderer::new();
    renderer.init()?;
    
    // Create game state
    let mut state = GameState::new(config);
    state.initialize_generative_grid();
    
    // Calculate frame duration
    let frame_duration = Duration::from_millis(1000 / state.config.game.target_fps as u64);
    
    // Main game loop
    loop {
        let frame_start = Instant::now();
        
        // Handle input (non-blocking with timeout)
        let input_timeout = Duration::from_millis(1);
        match handle_input(input_timeout) {
            Ok(PlayerAction::Quit) => break,
            Ok(action) => state.handle_player_action(action),
            Err(_) => {} // Ignore input errors
        }
        
        // Update game state
        state.update();
        
        // Render
        renderer.render(
            &state.generative_grid,
            &state.active_grid,
            &state.players,
            state.game_cycle,
        )?;
        
        // Check game over
        if state.is_game_over() {
            renderer.render_game_over(state.game_cycle, &state.players)?;
            
            // Wait for any key to exit
            let _ = handle_input(Duration::from_secs(60));
            break;
        }
        
        // Frame rate control
        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            std::thread::sleep(frame_duration - elapsed);
        }
    }
    
    Ok(())
}

fn main() {
    // Parse command line arguments
    let args: Vec<String> = env::args().collect();
    let config_path = if args.len() > 1 {
        &args[1]
    } else {
        "config.toml"
    };
    
    // Load or create configuration
    let config = match GameConfig::from_file(config_path) {
        Ok(cfg) => {
            println!("Loaded configuration from {}", config_path);
            cfg
        }
        Err(e) => {
            eprintln!("Warning: Could not load config file: {}", e);
            eprintln!("Using default configuration...");
            
            // Try to save default config
            let default_config = GameConfig::default_config();
            if let Err(e) = default_config.save_to_file(config_path) {
                eprintln!("Warning: Could not save default config: {}", e);
            } else {
                println!("Created default config file: {}", config_path);
            }
            
            default_config
        }
    };
    
    // Validate configuration
    if let Err(e) = config.validate() {
        eprintln!("Error: Invalid configuration: {}", e);
        std::process::exit(1);
    }
    
    println!("\n=== Starting Cybi ===");
    println!("Grid size: {}x{}", config.game.grid_width, config.game.grid_height);
    println!("Target FPS: {}", config.game.target_fps);
    println!("\nPlayer starting positions:");
    println!("  Player 1 (@): ({}, {})", config.players.player1_start.0, config.players.player1_start.1);
    println!("  Player 2 ($): ({}, {})", config.players.player2_start.0, config.players.player2_start.1);
    println!("\nInitial energy: {} units", config.game.initial_time_units);
    println!("Energy gain per cell: {} units", config.game.time_unit_gain);
    println!("\nMake sure your terminal is at least 80x50 characters!");
    println!("\nPress Enter to start...");
    
    // Wait for user to press a key
    std::io::stdin().read_line(&mut String::new()).unwrap();
    
    // Run the game
    if let Err(e) = run_game(config) {
        eprintln!("Error running game: {}", e);
        std::process::exit(1);
    }
    
    println!("\nThanks for playing Cybi!");
}
