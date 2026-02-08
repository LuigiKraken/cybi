use std::collections::HashMap;
use serde::Deserialize;

/// Value type for extensible cell attributes
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
}

/// A single cell in the grid with extensible attributes
#[derive(Debug, Clone)]
pub struct Cell {
    pub is_alive: bool,
    pub attributes: HashMap<String, Value>,
    pub lifespan: Option<u32>, // Some(n) means entity dies after n cycles, None means permanent
}

impl Cell {
    pub fn new() -> Self {
        Cell {
            is_alive: false,
            attributes: HashMap::new(),
            lifespan: None,
        }
    }

    pub fn alive() -> Self {
        Cell {
            is_alive: true,
            attributes: HashMap::new(),
            lifespan: None,
        }
    }

    pub fn with_lifespan(lifespan: u32) -> Self {
        Cell {
            is_alive: true,
            attributes: HashMap::new(),
            lifespan: Some(lifespan),
        }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::new()
    }
}

/// A 2D grid of cells
#[derive(Debug, Clone)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<Cell>>,
}

impl Grid {
    /// Create a new grid with all dead cells
    pub fn new(width: usize, height: usize) -> Self {
        let cells = vec![vec![Cell::new(); width]; height];
        Grid {
            width,
            height,
            cells,
        }
    }

    /// Get a cell at position (x, y)
    pub fn get(&self, x: usize, y: usize) -> Option<&Cell> {
        self.cells.get(y).and_then(|row| row.get(x))
    }

    /// Get a mutable reference to a cell at position (x, y)
    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        self.cells.get_mut(y).and_then(|row| row.get_mut(x))
    }

    /// Set a cell's alive state at position (x, y)
    pub fn set(&mut self, x: usize, y: usize, is_alive: bool) {
        if let Some(cell) = self.get_mut(x, y) {
            cell.is_alive = is_alive;
            if !is_alive {
                cell.lifespan = None;
            }
        }
    }

    /// Set a cell with a specific lifespan
    pub fn set_with_lifespan(&mut self, x: usize, y: usize, lifespan: u32) {
        if let Some(cell) = self.get_mut(x, y) {
            cell.is_alive = true;
            cell.lifespan = Some(lifespan);
        }
    }

    /// Check if a cell is alive at position (x, y)
    pub fn is_alive(&self, x: usize, y: usize) -> bool {
        self.get(x, y).map(|cell| cell.is_alive).unwrap_or(false)
    }

    /// Count live neighbors around a cell at (x, y)
    pub fn count_neighbors(&self, x: usize, y: usize) -> u8 {
        let mut count = 0;
        
        // Check all 8 surrounding cells
        for dy in -1..=1 {
            for dx in -1..=1 {
                // Skip the center cell
                if dx == 0 && dy == 0 {
                    continue;
                }
                
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                // Check bounds
                if nx >= 0 && ny >= 0 && (nx as usize) < self.width && (ny as usize) < self.height {
                    if self.is_alive(nx as usize, ny as usize) {
                        count += 1;
                    }
                }
            }
        }
        
        count
    }

    /// Clear the grid (set all cells to dead)
    pub fn clear(&mut self) {
        for row in &mut self.cells {
            for cell in row {
                cell.is_alive = false;
            }
        }
    }

    /// Set a pattern at the given position
    pub fn set_pattern(&mut self, x: usize, y: usize, pattern: &[Vec<bool>]) {
        for (dy, row) in pattern.iter().enumerate() {
            for (dx, &alive) in row.iter().enumerate() {
                let px = x + dx;
                let py = y + dy;
                if px < self.width && py < self.height {
                    self.set(px, py, alive);
                }
            }
        }
    }

    /// Decrement lifespans and kill cells that have expired
    pub fn update_lifespans(&mut self) {
        for row in &mut self.cells {
            for cell in row {
                if let Some(lifespan) = cell.lifespan {
                    if lifespan <= 1 {
                        cell.is_alive = false;
                        cell.lifespan = None;
                    } else {
                        cell.lifespan = Some(lifespan - 1);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grid_creation() {
        let grid = Grid::new(10, 10);
        assert_eq!(grid.width, 10);
        assert_eq!(grid.height, 10);
        assert_eq!(grid.cells.len(), 10);
        assert_eq!(grid.cells[0].len(), 10);
    }

    #[test]
    fn test_cell_access() {
        let mut grid = Grid::new(5, 5);
        grid.set(2, 2, true);
        assert!(grid.is_alive(2, 2));
        assert!(!grid.is_alive(0, 0));
    }

    #[test]
    fn test_neighbor_counting() {
        let mut grid = Grid::new(5, 5);
        // Create a pattern:
        // . . .
        // . X .
        // X X X
        grid.set(1, 1, true);
        grid.set(0, 2, true);
        grid.set(1, 2, true);
        grid.set(2, 2, true);
        
        // Cell at (1, 1) should have 3 neighbors
        assert_eq!(grid.count_neighbors(1, 1), 3);
        // Cell at (0, 0) should have 1 neighbor
        assert_eq!(grid.count_neighbors(0, 0), 1);
    }

    #[test]
    fn test_pattern_setting() {
        let mut grid = Grid::new(10, 10);
        let glider = vec![
            vec![false, true, false],
            vec![false, false, true],
            vec![true, true, true],
        ];
        grid.set_pattern(1, 1, &glider);
        
        assert!(!grid.is_alive(1, 1));
        assert!(grid.is_alive(2, 1));
        assert!(!grid.is_alive(3, 1));
    }
}
