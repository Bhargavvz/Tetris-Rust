//! Terminal Tetris - A pixel-perfect, arcade-authentic Tetris experience.
//!
//! Run with `cargo run` to start the game.

mod board;
mod constants;
mod game;
mod input;
mod render;
mod scoring;
mod tetromino;

use game::Game;
use std::io;
use std::panic;

/// Main entry point.
fn main() {
    // Set up panic hook to ensure terminal is restored on panic
    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        // Attempt to restore terminal
        let _ = crossterm::terminal::disable_raw_mode();
        let _ = crossterm::execute!(
            io::stdout(),
            crossterm::terminal::LeaveAlternateScreen,
            crossterm::cursor::Show
        );
        original_hook(panic_info);
    }));

    // Run the game
    if let Err(e) = run_game() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

/// Run the game with proper error handling.
fn run_game() -> io::Result<()> {
    let mut game = Game::new()?;
    game.run()
}
