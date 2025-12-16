//! Game configuration constants and timing values.
//!
//! All magic numbers are defined here for easy tuning and maintenance.

use std::time::Duration;

// ============================================================================
// BOARD DIMENSIONS
// ============================================================================

/// Width of the playfield in cells (standard Tetris width)
pub const BOARD_WIDTH: usize = 10;

/// Visible height of the playfield in rows
pub const BOARD_VISIBLE_HEIGHT: usize = 20;

/// Hidden buffer rows above the visible field for piece spawning
pub const BOARD_BUFFER_HEIGHT: usize = 4;

/// Total height including buffer zone
pub const BOARD_TOTAL_HEIGHT: usize = BOARD_VISIBLE_HEIGHT + BOARD_BUFFER_HEIGHT;

/// Each cell is represented by 2 characters for square aspect ratio
pub const CELL_WIDTH: usize = 2;

// ============================================================================
// TIMING CONSTANTS
// ============================================================================

/// Target frames per second
pub const TARGET_FPS: u32 = 60;

/// Duration of each frame in milliseconds
pub const FRAME_DURATION_MS: u64 = 1000 / TARGET_FPS as u64;

/// Frame duration as a Duration type
pub const FRAME_DURATION: Duration = Duration::from_millis(FRAME_DURATION_MS);

/// Gravity interval at level 0 (1 second per drop)
pub const LEVEL_0_GRAVITY_MS: u64 = 1000;

/// Lock delay - time before piece locks after landing (500ms)
pub const LOCK_DELAY_MS: u64 = 500;

/// Lock delay as Duration
pub const LOCK_DELAY: Duration = Duration::from_millis(LOCK_DELAY_MS);

/// Maximum number of lock delay resets per piece
pub const MAX_LOCK_RESETS: u32 = 15;

/// Line clear animation delay
pub const LINE_CLEAR_DELAY_MS: u64 = 300;

/// Line clear delay as Duration
pub const LINE_CLEAR_DELAY: Duration = Duration::from_millis(LINE_CLEAR_DELAY_MS);

/// Number of next pieces to preview
pub const NEXT_PREVIEW_COUNT: usize = 3;

/// Animation frame duration for effects
pub const ANIMATION_FRAME_MS: u64 = 50;

// ============================================================================
// INPUT TIMING (DAS - Delayed Auto-Shift)
// ============================================================================

/// Initial delay before auto-repeat starts (170ms)
pub const DAS_DELAY_MS: u64 = 170;

/// DAS delay as Duration
pub const DAS_DELAY: Duration = Duration::from_millis(DAS_DELAY_MS);

/// Auto-repeat rate - time between repeated moves (50ms)
pub const ARR_DELAY_MS: u64 = 50;

/// ARR delay as Duration
pub const ARR_DELAY: Duration = Duration::from_millis(ARR_DELAY_MS);

/// Soft drop speed multiplier (cells per frame effectively)
pub const SOFT_DROP_FACTOR: u32 = 20;

// ============================================================================
// SCORING CONSTANTS
// ============================================================================

/// Points for clearing 1 line (Single)
pub const SCORE_SINGLE: u32 = 100;

/// Points for clearing 2 lines (Double)
pub const SCORE_DOUBLE: u32 = 300;

/// Points for clearing 3 lines (Triple)
pub const SCORE_TRIPLE: u32 = 500;

/// Points for clearing 4 lines (Tetris)
pub const SCORE_TETRIS: u32 = 800;

/// Points per cell for soft drop
pub const SOFT_DROP_POINTS: u32 = 1;

/// Points per cell for hard drop
pub const HARD_DROP_POINTS: u32 = 2;

/// Combo bonus multiplier base
pub const COMBO_BONUS: u32 = 50;

/// Back-to-back Tetris multiplier (1.5x as integer math: multiply by 3, divide by 2)
pub const BACK_TO_BACK_NUMERATOR: u32 = 3;
pub const BACK_TO_BACK_DENOMINATOR: u32 = 2;

/// Lines required to advance one level
pub const LINES_PER_LEVEL: u32 = 10;

/// Maximum level (speed caps here)
pub const MAX_LEVEL: u32 = 29;

/// Starting level (can be changed for difficulty)
pub const STARTING_LEVEL: u32 = 0;

// ============================================================================
// SPAWN POSITIONS
// ============================================================================

/// Default X spawn position for most pieces (centered)
pub const DEFAULT_SPAWN_X: i32 = 3;

/// O-piece spawn X position
pub const O_SPAWN_X: i32 = 4;

/// Spawn Y position (top of visible area + buffer)
pub const SPAWN_Y: i32 = 20;

// ============================================================================
// RENDERING CONSTANTS
// ============================================================================

/// Filled cell character (block)
pub const CELL_FILLED: &str = "██";

/// Empty cell character
pub const CELL_EMPTY: &str = "  ";

/// Ghost piece character (semi-transparent)
pub const CELL_GHOST: &str = "░░";

/// Minimum terminal width required
pub const MIN_TERMINAL_WIDTH: u16 = 50;

/// Minimum terminal height required
pub const MIN_TERMINAL_HEIGHT: u16 = 26;

/// Playfield left margin (columns from left edge)
pub const PLAYFIELD_X_OFFSET: u16 = 4;

/// Playfield top margin (rows from top edge)
pub const PLAYFIELD_Y_OFFSET: u16 = 2;

/// Info panel X offset (relative to playfield right edge)
pub const INFO_PANEL_X_OFFSET: u16 = 3;

// ============================================================================
// COLOR DEFINITIONS (RGB values)
// ============================================================================

/// RGB colors for each tetromino type (brighter, more vibrant)
/// Order: I, O, T, S, Z, J, L
pub const PIECE_COLORS: [(u8, u8, u8); 7] = [
    (0, 240, 240),   // I - Cyan
    (240, 240, 0),   // O - Yellow
    (160, 0, 240),   // T - Purple
    (0, 240, 0),     // S - Green
    (240, 0, 0),     // Z - Red
    (0, 0, 240),     // J - Blue
    (240, 160, 0),   // L - Orange
];

/// Brighter colors for effects
pub const PIECE_COLORS_BRIGHT: [(u8, u8, u8); 7] = [
    (100, 255, 255), // I - Bright Cyan
    (255, 255, 100), // O - Bright Yellow
    (200, 100, 255), // T - Bright Purple
    (100, 255, 100), // S - Bright Green
    (255, 100, 100), // Z - Bright Red
    (100, 100, 255), // J - Bright Blue
    (255, 200, 100), // L - Bright Orange
];

/// Ghost piece color (gray)
pub const GHOST_COLOR: (u8, u8, u8) = (80, 80, 80);

/// Border color
pub const BORDER_COLOR: (u8, u8, u8) = (100, 100, 120);

/// Text color
pub const TEXT_COLOR: (u8, u8, u8) = (220, 220, 220);

/// Highlight color for important text
pub const HIGHLIGHT_COLOR: (u8, u8, u8) = (255, 215, 0);

/// Background color
pub const BG_COLOR: (u8, u8, u8) = (15, 15, 25);

/// Line clear flash color
pub const CLEAR_FLASH_COLOR: (u8, u8, u8) = (255, 255, 255);

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Calculate gravity interval for a given level using the Guideline formula.
/// 
/// Formula: (0.8 - (level * 0.007))^level seconds
/// 
/// # Arguments
/// * `level` - Current game level (0-29)
/// 
/// # Returns
/// Duration representing the time between automatic piece drops
pub fn get_gravity_interval(level: u32) -> Duration {
    let clamped_level = level.min(MAX_LEVEL);
    let seconds = (0.8 - (clamped_level as f64 * 0.007)).powf(clamped_level as f64);
    Duration::from_secs_f64(seconds.max(0.001)) // Minimum 1ms
}

/// Get the base score for clearing a specific number of lines.
/// 
/// # Arguments
/// * `lines` - Number of lines cleared (1-4)
/// 
/// # Returns
/// Base score before level multiplier
pub fn get_line_clear_score(lines: u32) -> u32 {
    match lines {
        1 => SCORE_SINGLE,
        2 => SCORE_DOUBLE,
        3 => SCORE_TRIPLE,
        4 => SCORE_TETRIS,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gravity_at_level_0() {
        let gravity = get_gravity_interval(0);
        assert_eq!(gravity, Duration::from_secs(1));
    }

    #[test]
    fn test_gravity_decreases_with_level() {
        let gravity_0 = get_gravity_interval(0);
        let gravity_5 = get_gravity_interval(5);
        let gravity_10 = get_gravity_interval(10);
        
        assert!(gravity_5 < gravity_0);
        assert!(gravity_10 < gravity_5);
    }

    #[test]
    fn test_gravity_has_minimum() {
        let gravity = get_gravity_interval(100);
        assert!(gravity >= Duration::from_millis(1));
    }

    #[test]
    fn test_line_clear_scores() {
        assert_eq!(get_line_clear_score(1), 100);
        assert_eq!(get_line_clear_score(2), 300);
        assert_eq!(get_line_clear_score(3), 500);
        assert_eq!(get_line_clear_score(4), 800);
        assert_eq!(get_line_clear_score(0), 0);
        assert_eq!(get_line_clear_score(5), 0);
    }
}
