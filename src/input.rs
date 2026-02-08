use crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::time::Duration;

/// Represents player movement direction
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Convert direction to delta coordinates (dx, dy)
    pub fn to_delta(&self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }
}

/// Represents a player action
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerAction {
    Move(u8, Direction), // (player_id, direction)
    Quit,
    None,
}

/// Handle keyboard input and return player action
pub fn handle_input(timeout: Duration) -> std::io::Result<PlayerAction> {
    // Poll for events with timeout
    if event::poll(timeout)? {
        if let Event::Key(key_event) = event::read()? {
            return Ok(parse_key_event(key_event));
        }
    }
    Ok(PlayerAction::None)
}

/// Parse a key event into a player action
fn parse_key_event(key_event: KeyEvent) -> PlayerAction {
    match key_event.code {
        // Player 1 controls (WASD)
        KeyCode::Char('w') | KeyCode::Char('W') => PlayerAction::Move(1, Direction::Up),
        KeyCode::Char('s') | KeyCode::Char('S') => PlayerAction::Move(1, Direction::Down),
        KeyCode::Char('a') | KeyCode::Char('A') => PlayerAction::Move(1, Direction::Left),
        KeyCode::Char('d') | KeyCode::Char('D') => PlayerAction::Move(1, Direction::Right),
        
        // Player 2 controls (Arrow keys)
        KeyCode::Up => PlayerAction::Move(2, Direction::Up),
        KeyCode::Down => PlayerAction::Move(2, Direction::Down),
        KeyCode::Left => PlayerAction::Move(2, Direction::Left),
        KeyCode::Right => PlayerAction::Move(2, Direction::Right),
        
        // Quit
        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => PlayerAction::Quit,
        
        _ => PlayerAction::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_direction_to_delta() {
        assert_eq!(Direction::Up.to_delta(), (0, -1));
        assert_eq!(Direction::Down.to_delta(), (0, 1));
        assert_eq!(Direction::Left.to_delta(), (-1, 0));
        assert_eq!(Direction::Right.to_delta(), (1, 0));
    }

    #[test]
    fn test_parse_key_event() {
        // Test Player 1 controls
        let key = KeyEvent::from(KeyCode::Char('w'));
        assert_eq!(parse_key_event(key), PlayerAction::Move(1, Direction::Up));
        
        let key = KeyEvent::from(KeyCode::Char('a'));
        assert_eq!(parse_key_event(key), PlayerAction::Move(1, Direction::Left));
        
        // Test Player 2 controls
        let key = KeyEvent::from(KeyCode::Up);
        assert_eq!(parse_key_event(key), PlayerAction::Move(2, Direction::Up));
        
        let key = KeyEvent::from(KeyCode::Left);
        assert_eq!(parse_key_event(key), PlayerAction::Move(2, Direction::Left));
        
        // Test quit
        let key = KeyEvent::from(KeyCode::Char('q'));
        assert_eq!(parse_key_event(key), PlayerAction::Quit);
        
        let key = KeyEvent::from(KeyCode::Esc);
        assert_eq!(parse_key_event(key), PlayerAction::Quit);
    }
}
