use crate::grid::Grid;
use serde::Deserialize;

/// A pattern that can be detected in the grid
#[derive(Debug, Clone, Deserialize)]
pub struct Pattern {
    pub name: String,
    pub pattern: Vec<Vec<bool>>,
    pub spawn_entity: String,
    #[serde(default)]
    pub entity_lifespan: Option<u32>, // How many cycles the spawned entity lives
}

impl Pattern {
    /// Get the width of the pattern
    pub fn width(&self) -> usize {
        self.pattern.first().map(|row| row.len()).unwrap_or(0)
    }

    /// Get the height of the pattern
    pub fn height(&self) -> usize {
        self.pattern.len()
    }

    /// Check if the pattern matches at the given position in the grid
    pub fn matches_at(&self, grid: &Grid, x: usize, y: usize) -> bool {
        let pattern_height = self.height();
        let pattern_width = self.width();
        
        // Check if pattern fits within grid bounds
        if x + pattern_width > grid.width || y + pattern_height > grid.height {
            return false;
        }
        
        // Check if all cells match
        for (dy, row) in self.pattern.iter().enumerate() {
            for (dx, &expected_alive) in row.iter().enumerate() {
                let grid_alive = grid.is_alive(x + dx, y + dy);
                if grid_alive != expected_alive {
                    return false;
                }
            }
        }
        
        true
    }
}

/// Detected pattern information
#[derive(Debug, Clone)]
pub struct DetectedPattern {
    pub x: usize,
    pub y: usize,
    pub entity_type: String,
    pub lifespan: Option<u32>,
}

/// Detect patterns in a grid and return their positions
pub fn detect_patterns(grid: &Grid, patterns: &[Pattern]) -> Vec<DetectedPattern> {
    let mut detected = Vec::new();
    
    for pattern in patterns {
        // Scan the grid for this pattern
        for y in 0..grid.height {
            for x in 0..grid.width {
                if pattern.matches_at(grid, x, y) {
                    detected.push(DetectedPattern {
                        x,
                        y,
                        entity_type: pattern.spawn_entity.clone(),
                        lifespan: pattern.entity_lifespan,
                    });
                }
            }
        }
    }
    
    detected
}

/// Spawn entities into the active grid based on detected patterns
pub fn spawn_entities(
    active_grid: &mut Grid,
    detected_patterns: &[DetectedPattern],
) {
    for pattern in detected_patterns {
        // Check if entity has a lifespan
        match pattern.entity_type.as_str() {
            "enemy" => {
                // Spawn a single cell enemy
                if let Some(lifespan) = pattern.lifespan {
                    active_grid.set_with_lifespan(pattern.x, pattern.y, lifespan);
                } else {
                    active_grid.set(pattern.x, pattern.y, true);
                }
            }
            "glider" => {
                // Spawn a glider pattern
                let glider = vec![
                    vec![false, true, false],
                    vec![false, false, true],
                    vec![true, true, true],
                ];
                active_grid.set_pattern(pattern.x, pattern.y, &glider);
            }
            _ => {
                // Default: spawn a single cell
                if let Some(lifespan) = pattern.lifespan {
                    active_grid.set_with_lifespan(pattern.x, pattern.y, lifespan);
                } else {
                    active_grid.set(pattern.x, pattern.y, true);
                }
            }
        }
    }
}

/// Pre-defined patterns
pub mod patterns {
    use super::Pattern;

    /// A glider pattern from Conway's Game of Life
    pub fn glider() -> Pattern {
        Pattern {
            name: "glider".to_string(),
            pattern: vec![
                vec![false, true, false],
                vec![false, false, true],
                vec![true, true, true],
            ],
            spawn_entity: "glider".to_string(),
            entity_lifespan: None, // Permanent, follows CA rules
        }
    }

    /// A blinker pattern (oscillator)
    pub fn blinker() -> Pattern {
        Pattern {
            name: "blinker".to_string(),
            pattern: vec![
                vec![true, true, true],
            ],
            spawn_entity: "enemy".to_string(),
            entity_lifespan: Some(5),
        }
    }

    /// A block pattern (still life) - 2x2 block
    pub fn block() -> Pattern {
        Pattern {
            name: "block".to_string(),
            pattern: vec![
                vec![true, true],
                vec![true, true],
            ],
            spawn_entity: "enemy".to_string(),
            entity_lifespan: Some(5), // Lives for 5 cycles
        }
    }

    /// A 2x2 block pattern for spawning temporary enemies
    pub fn block_2x2() -> Pattern {
        Pattern {
            name: "2x2_block".to_string(),
            pattern: vec![
                vec![true, true],
                vec![true, true],
            ],
            spawn_entity: "enemy".to_string(),
            entity_lifespan: Some(5), // Lives for 5 cycles
        }
    }

    /// A toad pattern (oscillator)
    pub fn toad() -> Pattern {
        Pattern {
            name: "toad".to_string(),
            pattern: vec![
                vec![false, true, true, true],
                vec![true, true, true, false],
            ],
            spawn_entity: "enemy".to_string(),
            entity_lifespan: Some(5),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pattern_dimensions() {
        let pattern = patterns::glider();
        assert_eq!(pattern.width(), 3);
        assert_eq!(pattern.height(), 3);
    }

    #[test]
    fn test_pattern_matching() {
        let mut grid = Grid::new(10, 10);
        
        // Set up a glider pattern at (2, 2)
        grid.set(3, 2, true);
        grid.set(4, 3, true);
        grid.set(2, 4, true);
        grid.set(3, 4, true);
        grid.set(4, 4, true);
        
        let glider = patterns::glider();
        assert!(glider.matches_at(&grid, 2, 2));
        assert!(!glider.matches_at(&grid, 0, 0));
    }

    #[test]
    fn test_pattern_detection() {
        let mut grid = Grid::new(10, 10);
        
        // Set up a glider
        grid.set(3, 2, true);
        grid.set(4, 3, true);
        grid.set(2, 4, true);
        grid.set(3, 4, true);
        grid.set(4, 4, true);
        
        let patterns_list = vec![patterns::glider()];
        let detected = detect_patterns(&grid, &patterns_list);
        
        assert_eq!(detected.len(), 1);
        assert_eq!(detected[0].x, 2);
        assert_eq!(detected[0].y, 2);
        assert_eq!(detected[0].entity_type, "glider");
    }

    #[test]
    fn test_spawn_entities() {
        let mut active_grid = Grid::new(10, 10);
        let detected = vec![DetectedPattern {
            x: 5,
            y: 5,
            entity_type: "enemy".to_string(),
            lifespan: None,
        }];
        
        spawn_entities(&mut active_grid, &detected);
        
        assert!(active_grid.is_alive(5, 5));
    }

    #[test]
    fn test_spawn_glider() {
        let mut active_grid = Grid::new(10, 10);
        let detected = vec![DetectedPattern {
            x: 2,
            y: 2,
            entity_type: "glider".to_string(),
            lifespan: None,
        }];
        
        spawn_entities(&mut active_grid, &detected);
        
        // Check glider pattern was spawned
        assert!(active_grid.is_alive(3, 2));
        assert!(active_grid.is_alive(4, 3));
        assert!(active_grid.is_alive(2, 4));
    }
}
