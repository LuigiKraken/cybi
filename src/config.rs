use crate::automata::CellularAutomataRules;
use crate::pattern::Pattern;
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// Game configuration loaded from TOML file
#[derive(Debug, Clone, Deserialize)]
pub struct GameConfig {
    pub game: GameSettings,
    pub generative_rules: CellularAutomataRules,
    pub active_rules: CellularAutomataRules,
    #[serde(default)]
    pub spawn_patterns: Vec<Pattern>,
    pub players: PlayerSettings,
}

/// General game settings
#[derive(Debug, Clone, Deserialize)]
pub struct GameSettings {
    pub grid_width: usize,
    pub grid_height: usize,
    pub target_fps: u32,
    pub initial_time_units: i32,
    pub time_unit_gain: i32,
}

/// Player spawn settings
#[derive(Debug, Clone, Deserialize)]
pub struct PlayerSettings {
    pub player1_start: (usize, usize),
    pub player2_start: (usize, usize),
}

impl GameConfig {
    /// Load configuration from a TOML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let contents = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read config file: {}", e))?;
        
        Self::from_str(&contents)
    }

    /// Parse configuration from a TOML string
    pub fn from_str(contents: &str) -> Result<Self, String> {
        toml::from_str(contents)
            .map_err(|e| format!("Failed to parse config: {}", e))
    }

    /// Create a default configuration
    pub fn default_config() -> Self {
        GameConfig {
            game: GameSettings {
                grid_width: 80,
                grid_height: 40,
                target_fps: 10,
                initial_time_units: 100,
                time_unit_gain: 10,
            },
            generative_rules: CellularAutomataRules::conway(),
            active_rules: CellularAutomataRules::conway(),
            spawn_patterns: vec![],
            players: PlayerSettings {
                player1_start: (10, 10),
                player2_start: (70, 30),
            },
        }
    }

    /// Save configuration to a TOML file
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), String> {
        let toml_string = self.to_toml_string()?;
        fs::write(path, toml_string)
            .map_err(|e| format!("Failed to write config file: {}", e))
    }

    /// Convert configuration to TOML string
    pub fn to_toml_string(&self) -> Result<String, String> {
        // Manually construct TOML string for better formatting
        let mut toml = String::new();
        
        toml.push_str("[game]\n");
        toml.push_str(&format!("grid_width = {}\n", self.game.grid_width));
        toml.push_str(&format!("grid_height = {}\n", self.game.grid_height));
        toml.push_str(&format!("target_fps = {}\n", self.game.target_fps));
        toml.push_str(&format!("initial_time_units = {}\n", self.game.initial_time_units));
        toml.push_str(&format!("time_unit_gain = {}\n\n", self.game.time_unit_gain));
        
        toml.push_str("[generative_rules]\n");
        toml.push_str(&format!("name = \"{}\"\n", self.generative_rules.name));
        toml.push_str(&format!("birth = {:?}\n", self.generative_rules.birth));
        toml.push_str(&format!("survival = {:?}\n\n", self.generative_rules.survival));
        
        toml.push_str("[active_rules]\n");
        toml.push_str(&format!("name = \"{}\"\n", self.active_rules.name));
        toml.push_str(&format!("birth = {:?}\n", self.active_rules.birth));
        toml.push_str(&format!("survival = {:?}\n\n", self.active_rules.survival));
        
        toml.push_str("[players]\n");
        toml.push_str(&format!("player1_start = [{}, {}]\n", 
            self.players.player1_start.0, self.players.player1_start.1));
        toml.push_str(&format!("player2_start = [{}, {}]\n\n", 
            self.players.player2_start.0, self.players.player2_start.1));
        
        // Add example pattern configuration (commented out)
        toml.push_str("# Example pattern configuration:\n");
        toml.push_str("# [[spawn_patterns]]\n");
        toml.push_str("# name = \"glider\"\n");
        toml.push_str("# spawn_entity = \"glider\"\n");
        toml.push_str("# pattern = [\n");
        toml.push_str("#     [false, true, false],\n");
        toml.push_str("#     [false, false, true],\n");
        toml.push_str("#     [true, true, true]\n");
        toml.push_str("# ]\n");
        
        Ok(toml)
    }

    /// Validate configuration values
    pub fn validate(&self) -> Result<(), String> {
        if self.game.grid_width == 0 || self.game.grid_height == 0 {
            return Err("Grid dimensions must be greater than 0".to_string());
        }
        
        if self.game.target_fps == 0 {
            return Err("Target FPS must be greater than 0".to_string());
        }
        
        if self.game.initial_time_units <= 0 {
            return Err("Initial time units must be positive".to_string());
        }
        
        // Validate player starting positions
        if self.players.player1_start.0 >= self.game.grid_width 
            || self.players.player1_start.1 >= self.game.grid_height {
            return Err("Player 1 starting position is out of bounds".to_string());
        }
        
        if self.players.player2_start.0 >= self.game.grid_width 
            || self.players.player2_start.1 >= self.game.grid_height {
            return Err("Player 2 starting position is out of bounds".to_string());
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = GameConfig::default_config();
        assert_eq!(config.game.grid_width, 80);
        assert_eq!(config.game.grid_height, 40);
        assert_eq!(config.game.target_fps, 10);
    }

    #[test]
    fn test_config_validation() {
        let config = GameConfig::default_config();
        assert!(config.validate().is_ok());
        
        let mut invalid_config = config.clone();
        invalid_config.game.grid_width = 0;
        assert!(invalid_config.validate().is_err());
    }

    #[test]
    fn test_config_to_toml() {
        let config = GameConfig::default_config();
        let toml_str = config.to_toml_string().unwrap();
        assert!(toml_str.contains("[game]"));
        assert!(toml_str.contains("grid_width"));
    }

    #[test]
    fn test_config_from_str() {
        let toml_str = r#"
            [game]
            grid_width = 60
            grid_height = 30
            target_fps = 15
            initial_time_units = 150
            time_unit_gain = 15

            [generative_rules]
            name = "Conway"
            birth = [3]
            survival = [2, 3]

            [active_rules]
            name = "Conway"
            birth = [3]
            survival = [2, 3]

            [players]
            player1_start = [5, 5]
            player2_start = [55, 25]
        "#;
        
        let config = GameConfig::from_str(toml_str).unwrap();
        assert_eq!(config.game.grid_width, 60);
        assert_eq!(config.game.grid_height, 30);
        assert_eq!(config.players.player1_start, (5, 5));
    }
}
