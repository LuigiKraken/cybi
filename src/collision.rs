use crate::character::BitCharacter;
use crate::grid::Grid;

/// Check if a player is colliding with a live cell in the generative grid
/// Returns true if collision occurred
pub fn check_generative_collision(player: &BitCharacter, generative_grid: &Grid) -> bool {
    if !player.is_alive {
        return false;
    }
    
    let (x, y) = player.position;
    generative_grid.is_alive(x, y)
}

/// Check if a player is colliding with a live cell in the active grid
/// Returns true if collision occurred (this causes death)
pub fn check_active_collision(player: &BitCharacter, active_grid: &Grid) -> bool {
    if !player.is_alive {
        return false;
    }
    
    let (x, y) = player.position;
    active_grid.is_alive(x, y)
}

/// Handle generative grid collision (grant time units)
pub fn handle_generative_collision(player: &mut BitCharacter, generative_grid: &Grid, time_gain: i32) {
    if check_generative_collision(player, generative_grid) {
        player.add_time(time_gain);
    }
}

/// Handle active grid collision (cause death)
pub fn handle_active_collision(player: &mut BitCharacter, active_grid: &Grid) {
    if check_active_collision(player, active_grid) {
        player.die();
    }
}

/// Check if two players are colliding with each other
pub fn check_player_collision(player1: &BitCharacter, player2: &BitCharacter) -> bool {
    if !player1.is_alive || !player2.is_alive {
        return false;
    }
    
    player1.position == player2.position
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generative_collision() {
        let mut grid = Grid::new(10, 10);
        grid.set(5, 5, true);
        
        let player_on_cell = BitCharacter::new(5, 5, 1, 100);
        let player_off_cell = BitCharacter::new(3, 3, 1, 100);
        
        assert!(check_generative_collision(&player_on_cell, &grid));
        assert!(!check_generative_collision(&player_off_cell, &grid));
    }

    #[test]
    fn test_active_collision() {
        let mut grid = Grid::new(10, 10);
        grid.set(7, 7, true);
        
        let player_on_cell = BitCharacter::new(7, 7, 1, 100);
        let player_off_cell = BitCharacter::new(2, 2, 1, 100);
        
        assert!(check_active_collision(&player_on_cell, &grid));
        assert!(!check_active_collision(&player_off_cell, &grid));
    }

    #[test]
    fn test_handle_generative_collision() {
        let mut grid = Grid::new(10, 10);
        grid.set(5, 5, true);
        
        let mut player = BitCharacter::new(5, 5, 1, 100);
        handle_generative_collision(&mut player, &grid, 10);
        
        assert_eq!(player.time_units, 110);
    }

    #[test]
    fn test_handle_active_collision() {
        let mut grid = Grid::new(10, 10);
        grid.set(5, 5, true);
        
        let mut player = BitCharacter::new(5, 5, 1, 100);
        handle_active_collision(&mut player, &grid);
        
        assert!(!player.is_alive);
    }

    #[test]
    fn test_player_collision() {
        let player1 = BitCharacter::new(5, 5, 1, 100);
        let player2_same = BitCharacter::new(5, 5, 2, 100);
        let player2_different = BitCharacter::new(6, 6, 2, 100);
        
        assert!(check_player_collision(&player1, &player2_same));
        assert!(!check_player_collision(&player1, &player2_different));
    }

    #[test]
    fn test_dead_player_no_collision() {
        let mut grid = Grid::new(10, 10);
        grid.set(5, 5, true);
        
        let mut player = BitCharacter::new(5, 5, 1, 100);
        player.die();
        
        assert!(!check_generative_collision(&player, &grid));
        assert!(!check_active_collision(&player, &grid));
    }
}
