/// A player-controlled bit-character
#[derive(Debug, Clone)]
pub struct BitCharacter {
    pub position: (usize, usize),
    pub time_units: i32,
    pub is_alive: bool,
    pub player_id: u8,
}

impl BitCharacter {
    /// Create a new bit-character at the given position
    pub fn new(x: usize, y: usize, player_id: u8, initial_time_units: i32) -> Self {
        BitCharacter {
            position: (x, y),
            time_units: initial_time_units,
            is_alive: true,
            player_id,
        }
    }

    /// Decrease time units by 1
    pub fn tick(&mut self) {
        if self.is_alive {
            self.time_units -= 1;
            if self.time_units <= 0 {
                self.is_alive = false;
            }
        }
    }

    /// Add time units (from collecting energy)
    pub fn add_time(&mut self, amount: i32) {
        if self.is_alive {
            self.time_units += amount;
        }
    }

    /// Kill the character
    pub fn die(&mut self) {
        self.is_alive = false;
    }

    /// Move the character by delta coordinates
    pub fn move_by(&mut self, dx: i32, dy: i32, max_x: usize, max_y: usize) -> bool {
        if !self.is_alive {
            return false;
        }

        let new_x = (self.position.0 as i32 + dx).max(0).min(max_x as i32 - 1) as usize;
        let new_y = (self.position.1 as i32 + dy).max(0).min(max_y as i32 - 1) as usize;

        // Only move if position actually changed (not at boundary)
        if new_x != self.position.0 || new_y != self.position.1 {
            self.position = (new_x, new_y);
            true
        } else {
            false
        }
    }

    /// Move to a specific position (with bounds checking)
    pub fn move_to(&mut self, x: usize, y: usize, max_x: usize, max_y: usize) -> bool {
        if !self.is_alive {
            return false;
        }

        if x < max_x && y < max_y {
            self.position = (x, y);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_character_creation() {
        let character = BitCharacter::new(5, 5, 1, 100);
        assert_eq!(character.position, (5, 5));
        assert_eq!(character.time_units, 100);
        assert!(character.is_alive);
        assert_eq!(character.player_id, 1);
    }

    #[test]
    fn test_time_tick() {
        let mut character = BitCharacter::new(0, 0, 1, 3);
        assert!(character.is_alive);
        
        character.tick();
        assert_eq!(character.time_units, 2);
        assert!(character.is_alive);
        
        character.tick();
        assert_eq!(character.time_units, 1);
        assert!(character.is_alive);
        
        character.tick();
        assert_eq!(character.time_units, 0);
        assert!(!character.is_alive);
    }

    #[test]
    fn test_add_time() {
        let mut character = BitCharacter::new(0, 0, 1, 50);
        character.add_time(25);
        assert_eq!(character.time_units, 75);
    }

    #[test]
    fn test_movement() {
        let mut character = BitCharacter::new(5, 5, 1, 100);
        
        // Move right
        assert!(character.move_by(1, 0, 10, 10));
        assert_eq!(character.position, (6, 5));
        
        // Move down
        assert!(character.move_by(0, 1, 10, 10));
        assert_eq!(character.position, (6, 6));
        
        // Move left
        assert!(character.move_by(-1, 0, 10, 10));
        assert_eq!(character.position, (5, 6));
        
        // Move up
        assert!(character.move_by(0, -1, 10, 10));
        assert_eq!(character.position, (5, 5));
    }

    #[test]
    fn test_boundary_checking() {
        let mut character = BitCharacter::new(0, 0, 1, 100);
        
        // Try to move past left boundary
        assert!(!character.move_by(-1, 0, 10, 10));
        assert_eq!(character.position, (0, 0));
        
        // Try to move past top boundary
        assert!(!character.move_by(0, -1, 10, 10));
        assert_eq!(character.position, (0, 0));
        
        // Move to bottom-right corner
        character.move_to(9, 9, 10, 10);
        
        // Try to move past right boundary
        assert!(!character.move_by(1, 0, 10, 10));
        assert_eq!(character.position, (9, 9));
        
        // Try to move past bottom boundary
        assert!(!character.move_by(0, 1, 10, 10));
        assert_eq!(character.position, (9, 9));
    }

    #[test]
    fn test_death() {
        let mut character = BitCharacter::new(5, 5, 1, 100);
        character.die();
        assert!(!character.is_alive);
        
        // Dead character can't move
        assert!(!character.move_by(1, 0, 10, 10));
        assert_eq!(character.position, (5, 5));
    }
}
