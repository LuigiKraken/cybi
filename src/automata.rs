use crate::grid::Grid;
use serde::Deserialize;

/// Cellular automata rules configuration
#[derive(Debug, Clone, Deserialize)]
pub struct CellularAutomataRules {
    pub name: String,
    pub birth: Vec<u8>,      // Neighbors needed for dead cell to become alive
    pub survival: Vec<u8>,   // Neighbors needed for live cell to survive
}

impl CellularAutomataRules {
    /// Conway's Game of Life rules
    pub fn conway() -> Self {
        CellularAutomataRules {
            name: "Conway".to_string(),
            birth: vec![3],
            survival: vec![2, 3],
        }
    }

    /// Apply rules to determine if a cell should be alive in the next generation
    pub fn apply(&self, is_alive: bool, neighbor_count: u8) -> bool {
        if is_alive {
            self.survival.contains(&neighbor_count)
        } else {
            self.birth.contains(&neighbor_count)
        }
    }
}

/// Update a grid according to cellular automata rules
/// Note: Cells with lifespans are preserved and not affected by CA rules
pub fn update_grid(grid: &Grid, rules: &CellularAutomataRules) -> Grid {
    let mut new_grid = Grid::new(grid.width, grid.height);
    
    for y in 0..grid.height {
        for x in 0..grid.width {
            let cell = grid.get(x, y).unwrap();
            
            // If cell has a lifespan, preserve it (don't apply CA rules)
            if cell.lifespan.is_some() {
                if let Some(new_cell) = new_grid.get_mut(x, y) {
                    new_cell.is_alive = cell.is_alive;
                    new_cell.lifespan = cell.lifespan;
                }
            } else {
                // Apply cellular automata rules for cells without lifespans
                let is_alive = cell.is_alive;
                let neighbors = grid.count_neighbors(x, y);
                let new_state = rules.apply(is_alive, neighbors);
                new_grid.set(x, y, new_state);
            }
        }
    }
    
    new_grid
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conway_rules() {
        let rules = CellularAutomataRules::conway();
        
        // Dead cell with 3 neighbors becomes alive
        assert!(rules.apply(false, 3));
        
        // Dead cell with 2 neighbors stays dead
        assert!(!rules.apply(false, 2));
        
        // Live cell with 2 neighbors survives
        assert!(rules.apply(true, 2));
        
        // Live cell with 3 neighbors survives
        assert!(rules.apply(true, 3));
        
        // Live cell with 1 neighbor dies
        assert!(!rules.apply(true, 1));
        
        // Live cell with 4 neighbors dies
        assert!(!rules.apply(true, 4));
    }

    #[test]
    fn test_grid_update() {
        let mut grid = Grid::new(5, 5);
        
        // Create a blinker pattern (oscillates between horizontal and vertical)
        // . . . . .
        // . X X X .
        // . . . . .
        grid.set(1, 1, true);
        grid.set(2, 1, true);
        grid.set(3, 1, true);
        
        let rules = CellularAutomataRules::conway();
        let new_grid = update_grid(&grid, &rules);
        
        // After one step, should become vertical:
        // . . X . .
        // . . X . .
        // . . X . .
        assert!(new_grid.is_alive(2, 0));
        assert!(new_grid.is_alive(2, 1));
        assert!(new_grid.is_alive(2, 2));
        assert!(!new_grid.is_alive(1, 1));
        assert!(!new_grid.is_alive(3, 1));
    }
}
