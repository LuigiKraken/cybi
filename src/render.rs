use crate::character::BitCharacter;
use crate::grid::Grid;
use crossterm::{
    cursor,
    execute,
    style::{Color, Print, ResetColor, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};
use std::io::{self, Write};

/// Render the game state to the terminal
pub struct Renderer {
    stdout: io::Stdout,
}

impl Renderer {
    /// Create a new renderer
    pub fn new() -> Self {
        Renderer {
            stdout: io::stdout(),
        }
    }

    /// Initialize the terminal for rendering
    pub fn init(&mut self) -> io::Result<()> {
        terminal::enable_raw_mode()?;
        execute!(
            self.stdout,
            terminal::EnterAlternateScreen,
            cursor::Hide
        )?;
        Ok(())
    }

    /// Restore the terminal to normal mode
    pub fn cleanup(&mut self) -> io::Result<()> {
        execute!(
            self.stdout,
            cursor::Show,
            terminal::LeaveAlternateScreen
        )?;
        terminal::disable_raw_mode()?;
        Ok(())
    }

    /// Clear the screen
    pub fn clear(&mut self) -> io::Result<()> {
        execute!(self.stdout, Clear(ClearType::All))?;
        Ok(())
    }

    /// Render the complete game state
    pub fn render(
        &mut self,
        generative_grid: &Grid,
        active_grid: &Grid,
        players: &[BitCharacter],
        game_cycle: u64,
    ) -> io::Result<()> {
        self.clear()?;
        
        // Render header
        self.render_header(players, game_cycle)?;
        
        // Render the grids
        self.render_grids(generative_grid, active_grid, players)?;
        
        // Render footer
        self.render_footer()?;
        
        self.stdout.flush()?;
        Ok(())
    }

    /// Render the header with player stats
    fn render_header(&mut self, players: &[BitCharacter], game_cycle: u64) -> io::Result<()> {
        execute!(self.stdout, cursor::MoveTo(0, 0))?;
        
        // Title bar
        execute!(
            self.stdout,
            SetForegroundColor(Color::Cyan),
            Print("╔═══════════════════════════════════════════════════════════════════════════╗\n\r"),
            Print("║                    CYBI - Dual Layer Cellular Game                        ║\n\r"),
            Print("╠═══════════════════════════════════════════════════════════════════════════╣\n\r"),
            ResetColor
        )?;

        // Player stats - one line per player for better visibility
        for player in players.iter() {
            let status_color = if player.is_alive {
                if player.time_units > 50 {
                    Color::Green
                } else if player.time_units > 20 {
                    Color::Yellow
                } else {
                    Color::Red
                }
            } else {
                Color::DarkGrey
            };
            
            let symbol = if player.player_id == 1 { "@" } else { "$" };
            let status = if player.is_alive { "ALIVE" } else { "DEAD " };
            
            execute!(
                self.stdout,
                Print("║ "),
                SetForegroundColor(status_color),
                Print(format!("Player {} [{}]", player.player_id, symbol)),
                ResetColor,
                Print(" | "),
                SetForegroundColor(Color::White),
                Print("ENERGY: "),
                SetForegroundColor(status_color),
                Print(format!("{:3}", player.time_units)),
                ResetColor,
                Print(" | Status: "),
                SetForegroundColor(status_color),
                Print(status),
                ResetColor,
                Print(&format!(" | Pos: ({:2},{:2})", player.position.0, player.position.1)),
                Print(&format!("{:>20}║\n\r", "")),
            )?;
        }
        
        // Cycle counter
        execute!(
            self.stdout,
            SetForegroundColor(Color::Cyan),
            Print("╠═══════════════════════════════════════════════════════════════════════════╣\n\r"),
            Print(format!("║ Cycle: {:6}                                                                ║\n\r", game_cycle)),
            Print("╚═══════════════════════════════════════════════════════════════════════════╝\n\r"),
            ResetColor
        )?;
        
        Ok(())
    }

    /// Render the grids with players overlaid
    fn render_grids(
        &mut self,
        generative_grid: &Grid,
        active_grid: &Grid,
        players: &[BitCharacter],
    ) -> io::Result<()> {
        for y in 0..generative_grid.height {
            execute!(self.stdout, Print("  "))?; // Left padding
            
            for x in 0..generative_grid.width {
                // Check if a player is at this position
                let player_at_pos = players.iter().find(|p| p.is_alive && p.position == (x, y));
                
                if let Some(player) = player_at_pos {
                    // Render player
                    let (color, symbol) = if player.player_id == 1 {
                        (Color::Green, '@')
                    } else {
                        (Color::Blue, '$')
                    };
                    
                    execute!(
                        self.stdout,
                        SetForegroundColor(color),
                        Print(symbol),
                        ResetColor
                    )?;
                } else if active_grid.is_alive(x, y) {
                    // Render active grid entity (enemy)
                    execute!(
                        self.stdout,
                        SetForegroundColor(Color::Red),
                        Print('█'),
                        ResetColor
                    )?;
                } else if generative_grid.is_alive(x, y) {
                    // Render generative grid cell (background energy)
                    execute!(
                        self.stdout,
                        SetForegroundColor(Color::DarkGrey),
                        Print('░'),
                        ResetColor
                    )?;
                } else {
                    // Empty space
                    execute!(self.stdout, Print(' '))?;
                }
            }
            
            execute!(self.stdout, Print("\n\r"))?;
        }
        
        Ok(())
    }

    /// Render the footer with controls
    fn render_footer(&mut self) -> io::Result<()> {
        execute!(
            self.stdout,
            SetForegroundColor(Color::Cyan),
            Print("╔═══════════════════════════════════════════════════════════════════════════╗\n\r"),
            Print("║ Controls: P1: WASD  |  P2: Arrow Keys  |  Q/ESC: Quit                    ║\n\r"),
            Print("║ Goal: Collect energy (░) from background, avoid enemies (█)              ║\n\r"),
            Print("╚═══════════════════════════════════════════════════════════════════════════╝"),
            ResetColor
        )?;
        
        Ok(())
    }

    /// Display game over screen
    pub fn render_game_over(&mut self, final_cycle: u64, players: &[BitCharacter]) -> io::Result<()> {
        self.clear()?;
        
        execute!(
            self.stdout,
            cursor::MoveTo(0, 5),
            SetForegroundColor(Color::Red),
            Print("╔═══════════════════════════════════════════════════════════════════════════╗\n\r"),
            Print("║                                GAME OVER                                  ║\n\r"),
            Print("╚═══════════════════════════════════════════════════════════════════════════╝\n\r"),
            ResetColor
        )?;
        
        execute!(
            self.stdout,
            Print(format!("\n\r  Final Cycle: {}\n\r\n\r", final_cycle))
        )?;
        
        for player in players {
            let status = if player.is_alive { "Survived!" } else { "Died" };
            execute!(
                self.stdout,
                Print(format!("  Player {}: {} (Final Time Units: {})\n\r", 
                    player.player_id, status, player.time_units))
            )?;
        }
        
        execute!(
            self.stdout,
            Print("\n\r  Press any key to exit...\n\r")
        )?;
        
        self.stdout.flush()?;
        Ok(())
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // Ensure cleanup happens even if there's an error
        let _ = self.cleanup();
    }
}
