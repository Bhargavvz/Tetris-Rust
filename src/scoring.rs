//! Scoring system and statistics tracking.
//!
//! Implements the standard Tetris scoring system with level progression,
//! combo tracking, and back-to-back Tetris bonuses.

use crate::constants::{
    get_line_clear_score, BACK_TO_BACK_DENOMINATOR, BACK_TO_BACK_NUMERATOR,
    COMBO_BONUS, HARD_DROP_POINTS, LINES_PER_LEVEL, MAX_LEVEL,
    SOFT_DROP_POINTS, STARTING_LEVEL,
};
use std::time::{Duration, Instant};

/// Tracks all scoring and statistics for a game session.
#[derive(Debug, Clone)]
pub struct ScoreManager {
    /// Current score
    score: u32,
    /// Current level (affects speed and point multiplier)
    level: u32,
    /// Total lines cleared
    lines_cleared: u32,
    /// Number of Tetris clears (4 lines)
    tetris_count: u32,
    /// Current combo count (consecutive line clears)
    combo: u32,
    /// Whether the last line clear was a Tetris (for back-to-back)
    last_was_tetris: bool,
    /// Total pieces placed
    pieces_placed: u32,
    /// Game start time
    start_time: Instant,
    /// Total pause duration (subtracted from play time)
    pause_duration: Duration,
    /// Singles count
    singles: u32,
    /// Doubles count
    doubles: u32,
    /// Triples count
    triples: u32,
}

impl Default for ScoreManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ScoreManager {
    /// Create a new score manager with default starting values.
    pub fn new() -> Self {
        Self {
            score: 0,
            level: STARTING_LEVEL,
            lines_cleared: 0,
            tetris_count: 0,
            combo: 0,
            last_was_tetris: false,
            pieces_placed: 0,
            start_time: Instant::now(),
            pause_duration: Duration::ZERO,
            singles: 0,
            doubles: 0,
            triples: 0,
        }
    }

    /// Create a new score manager starting at a specific level.
    pub fn with_starting_level(level: u32) -> Self {
        Self {
            level: level.min(MAX_LEVEL),
            ..Self::new()
        }
    }

    /// Get the current score.
    pub fn score(&self) -> u32 {
        self.score
    }

    /// Get the current level.
    pub fn level(&self) -> u32 {
        self.level
    }

    /// Get total lines cleared.
    pub fn lines_cleared(&self) -> u32 {
        self.lines_cleared
    }

    /// Get Tetris count.
    pub fn tetris_count(&self) -> u32 {
        self.tetris_count
    }

    /// Get current combo.
    pub fn combo(&self) -> u32 {
        self.combo
    }

    /// Get pieces placed count.
    pub fn pieces_placed(&self) -> u32 {
        self.pieces_placed
    }

    /// Get singles count.
    pub fn singles(&self) -> u32 {
        self.singles
    }

    /// Get doubles count.
    pub fn doubles(&self) -> u32 {
        self.doubles
    }

    /// Get triples count.
    pub fn triples(&self) -> u32 {
        self.triples
    }

    /// Get the elapsed play time (excluding pauses).
    pub fn play_time(&self) -> Duration {
        self.start_time.elapsed().saturating_sub(self.pause_duration)
    }

    /// Calculate pieces per minute.
    pub fn pieces_per_minute(&self) -> u32 {
        let secs = self.play_time().as_secs_f64();
        if secs < 1.0 {
            return 0;
        }
        ((self.pieces_placed as f64 / secs) * 60.0) as u32
    }

    /// Add pause duration to track actual play time.
    pub fn add_pause_duration(&mut self, duration: Duration) {
        self.pause_duration += duration;
    }

    /// Record a piece being placed.
    pub fn record_piece_placed(&mut self) {
        self.pieces_placed += 1;
    }

    /// Add points for soft dropping.
    /// 
    /// # Arguments
    /// * `cells` - Number of cells dropped
    pub fn add_soft_drop_points(&mut self, cells: u32) {
        self.score += cells * SOFT_DROP_POINTS;
    }

    /// Add points for hard dropping.
    /// 
    /// # Arguments
    /// * `cells` - Number of cells dropped
    pub fn add_hard_drop_points(&mut self, cells: u32) {
        self.score += cells * HARD_DROP_POINTS;
    }

    /// Process a line clear and award points.
    /// 
    /// # Arguments
    /// * `lines` - Number of lines cleared (1-4)
    /// 
    /// # Returns
    /// The points awarded for this clear
    pub fn add_line_clear(&mut self, lines: u32) -> u32 {
        if lines == 0 {
            // No lines cleared, break combo
            self.combo = 0;
            return 0;
        }

        // Track statistics
        self.lines_cleared += lines;
        match lines {
            1 => self.singles += 1,
            2 => self.doubles += 1,
            3 => self.triples += 1,
            4 => self.tetris_count += 1,
            _ => {}
        }

        // Calculate base score
        let base_score = get_line_clear_score(lines);
        
        // Apply level multiplier (level + 1 to avoid 0 multiplier at level 0)
        let level_multiplier = self.level + 1;
        let mut points = base_score * level_multiplier;

        // Back-to-back Tetris bonus
        let is_tetris = lines == 4;
        if is_tetris && self.last_was_tetris {
            points = (points * BACK_TO_BACK_NUMERATOR) / BACK_TO_BACK_DENOMINATOR;
        }
        self.last_was_tetris = is_tetris;

        // Combo bonus
        if self.combo > 0 {
            let combo_points = COMBO_BONUS * self.combo * level_multiplier;
            points += combo_points;
        }
        self.combo += 1;

        // Add to total score
        self.score += points;

        // Check for level up
        self.check_level_up();

        points
    }

    /// Reset combo (called when a piece locks without clearing lines).
    pub fn reset_combo(&mut self) {
        self.combo = 0;
        self.last_was_tetris = false;
    }

    /// Check if the player should level up based on lines cleared.
    fn check_level_up(&mut self) {
        let target_lines = (self.level + 1) * LINES_PER_LEVEL;
        if self.lines_cleared >= target_lines && self.level < MAX_LEVEL {
            self.level += 1;
        }
    }

    /// Get a formatted string of the play time (MM:SS).
    pub fn formatted_play_time(&self) -> String {
        let total_secs = self.play_time().as_secs();
        let minutes = total_secs / 60;
        let seconds = total_secs % 60;
        format!("{:02}:{:02}", minutes, seconds)
    }

    /// Reset all statistics for a new game.
    pub fn reset(&mut self) {
        *self = Self::with_starting_level(self.level);
    }

    /// Reset and start at level 0.
    pub fn reset_full(&mut self) {
        *self = Self::new();
    }
}

/// Represents the result of a line clear for display purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineClearType {
    Single,
    Double,
    Triple,
    Tetris,
    BackToBackTetris,
}

impl LineClearType {
    /// Get the name of this clear type.
    pub const fn name(self) -> &'static str {
        match self {
            LineClearType::Single => "SINGLE",
            LineClearType::Double => "DOUBLE",
            LineClearType::Triple => "TRIPLE",
            LineClearType::Tetris => "TETRIS",
            LineClearType::BackToBackTetris => "B2B TETRIS",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_score_manager() {
        let sm = ScoreManager::new();
        assert_eq!(sm.score(), 0);
        assert_eq!(sm.level(), STARTING_LEVEL);
        assert_eq!(sm.lines_cleared(), 0);
    }

    #[test]
    fn test_single_line_clear() {
        let mut sm = ScoreManager::new();
        let points = sm.add_line_clear(1);
        assert_eq!(points, 100); // 100 * (0 + 1)
        assert_eq!(sm.score(), 100);
        assert_eq!(sm.lines_cleared(), 1);
        assert_eq!(sm.singles(), 1);
    }

    #[test]
    fn test_tetris() {
        let mut sm = ScoreManager::new();
        let points = sm.add_line_clear(4);
        assert_eq!(points, 800); // 800 * (0 + 1)
        assert_eq!(sm.tetris_count(), 1);
    }

    #[test]
    fn test_back_to_back_tetris() {
        let mut sm = ScoreManager::new();
        sm.add_line_clear(4); // First Tetris
        let points = sm.add_line_clear(4); // Back-to-back
        // 800 * 1 * 1.5 = 1200, plus combo bonus
        assert!(points > 800);
    }

    #[test]
    fn test_combo() {
        let mut sm = ScoreManager::new();
        sm.add_line_clear(1);
        assert_eq!(sm.combo(), 1);
        sm.add_line_clear(1);
        assert_eq!(sm.combo(), 2);
        sm.reset_combo();
        assert_eq!(sm.combo(), 0);
    }

    #[test]
    fn test_soft_drop_points() {
        let mut sm = ScoreManager::new();
        sm.add_soft_drop_points(10);
        assert_eq!(sm.score(), 10);
    }

    #[test]
    fn test_hard_drop_points() {
        let mut sm = ScoreManager::new();
        sm.add_hard_drop_points(10);
        assert_eq!(sm.score(), 20);
    }

    #[test]
    fn test_level_up() {
        let mut sm = ScoreManager::new();
        // Clear 10 lines to level up
        for _ in 0..10 {
            sm.add_line_clear(1);
        }
        assert_eq!(sm.level(), 1);
    }

    #[test]
    fn test_starting_level() {
        let sm = ScoreManager::with_starting_level(5);
        assert_eq!(sm.level(), 5);
    }

    #[test]
    fn test_max_level() {
        let sm = ScoreManager::with_starting_level(100);
        assert_eq!(sm.level(), MAX_LEVEL);
    }
}
