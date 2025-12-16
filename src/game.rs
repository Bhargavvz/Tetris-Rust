//! Core game logic and state machine.
//!
//! This module contains the main game loop, state management, and
//! coordinates all other game systems.

use crate::board::Board;
use crate::constants::{
    get_gravity_interval, ANIMATION_FRAME_MS, FRAME_DURATION, LINE_CLEAR_DELAY, LOCK_DELAY,
    MAX_LOCK_RESETS, NEXT_PREVIEW_COUNT, SOFT_DROP_FACTOR,
};
use crate::input::{GameAction, InputHandler};
use crate::render::{Renderer, VisualEffect};
use crate::scoring::ScoreManager;
use crate::tetromino::{Tetromino, TetrominoType};
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::time::{Duration, Instant};

/// Game state machine states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    /// Main menu
    Menu,
    /// Active gameplay
    Playing,
    /// Game is paused
    Paused,
    /// Game over screen
    GameOver,
    /// Exit requested
    Quitting,
}

/// Line clear type for display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearType {
    Single,
    Double,
    Triple,
    Tetris,
    BackToBackTetris,
}

impl ClearType {
    pub fn name(self) -> &'static str {
        match self {
            ClearType::Single => "SINGLE",
            ClearType::Double => "DOUBLE",
            ClearType::Triple => "TRIPLE",
            ClearType::Tetris => "TETRIS",
            ClearType::BackToBackTetris => "B2B TETRIS",
        }
    }
}

/// 7-bag randomizer for fair piece distribution.
#[derive(Debug)]
struct PieceBag {
    pieces: Vec<TetrominoType>,
    index: usize,
    next_bag: Vec<TetrominoType>,
}

impl PieceBag {
    fn new() -> Self {
        let mut bag = Self {
            pieces: Self::shuffled_bag(),
            index: 0,
            next_bag: Self::shuffled_bag(),
        };
        bag
    }

    fn shuffled_bag() -> Vec<TetrominoType> {
        let mut bag: Vec<TetrominoType> = TetrominoType::ALL.to_vec();
        bag.shuffle(&mut thread_rng());
        bag
    }

    fn next(&mut self) -> TetrominoType {
        if self.index >= self.pieces.len() {
            std::mem::swap(&mut self.pieces, &mut self.next_bag);
            self.next_bag = Self::shuffled_bag();
            self.index = 0;
        }

        let piece = self.pieces[self.index];
        self.index += 1;
        piece
    }

    fn peek(&self, count: usize) -> Vec<TetrominoType> {
        let mut result = Vec::with_capacity(count);
        let mut idx = self.index;
        let mut from_current = true;

        for _ in 0..count {
            if from_current && idx < self.pieces.len() {
                result.push(self.pieces[idx]);
                idx += 1;
            } else {
                if from_current {
                    from_current = false;
                    idx = 0;
                }
                if idx < self.next_bag.len() {
                    result.push(self.next_bag[idx]);
                    idx += 1;
                }
            }
        }

        result
    }

    fn reset(&mut self) {
        self.pieces = Self::shuffled_bag();
        self.next_bag = Self::shuffled_bag();
        self.index = 0;
    }
}

/// Main game structure.
pub struct Game {
    state: GameState,
    board: Board,
    current_piece: Option<Tetromino>,
    hold_piece: Option<TetrominoType>,
    can_hold: bool,
    piece_bag: PieceBag,
    score: ScoreManager,
    input: InputHandler,
    renderer: Renderer,
    last_gravity: Instant,
    lock_timer: Option<Instant>,
    lock_resets: u32,
    pause_start: Option<Instant>,
    line_clear_timer: Option<Instant>,
    clearing_rows: Vec<usize>,
    /// Last clear type for display
    last_clear_type: Option<ClearType>,
    /// Time when last clear type was set
    clear_display_time: Option<Instant>,
    /// Animation phase for line clear
    animation_phase: u8,
    /// Last animation frame time
    last_animation_frame: Instant,
    /// Was the last clear a tetris (for back-to-back tracking)
    last_was_tetris: bool,
}

impl Game {
    /// Create a new game instance.
    pub fn new() -> std::io::Result<Self> {
        let renderer = Renderer::new()?;

        Ok(Self {
            state: GameState::Menu,
            board: Board::new(),
            current_piece: None,
            hold_piece: None,
            can_hold: true,
            piece_bag: PieceBag::new(),
            score: ScoreManager::new(),
            input: InputHandler::new(),
            renderer,
            last_gravity: Instant::now(),
            lock_timer: None,
            lock_resets: 0,
            pause_start: None,
            line_clear_timer: None,
            clearing_rows: Vec::new(),
            last_clear_type: None,
            clear_display_time: None,
            animation_phase: 0,
            last_animation_frame: Instant::now(),
            last_was_tetris: false,
        })
    }

    /// Run the main game loop.
    pub fn run(&mut self) -> std::io::Result<()> {
        loop {
            let frame_start = Instant::now();

            if !self.renderer.check_terminal_size()? {
                self.renderer.render_size_error()?;
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }

            let actions = self.input.poll(Duration::from_millis(1));
            for action in actions {
                self.handle_action(action);
            }

            if self.state == GameState::Quitting {
                break;
            }

            if self.state == GameState::Playing {
                self.update();
            }

            self.render()?;

            let elapsed = frame_start.elapsed();
            if elapsed < FRAME_DURATION {
                std::thread::sleep(FRAME_DURATION - elapsed);
            }
        }

        Ok(())
    }

    fn handle_action(&mut self, action: GameAction) {
        match self.state {
            GameState::Menu => self.handle_menu_action(action),
            GameState::Playing => self.handle_playing_action(action),
            GameState::Paused => self.handle_paused_action(action),
            GameState::GameOver => self.handle_game_over_action(action),
            GameState::Quitting => {}
        }
    }

    fn handle_menu_action(&mut self, action: GameAction) {
        match action {
            GameAction::HardDrop | GameAction::RotateCW => {
                self.start_game();
            }
            GameAction::Quit => {
                self.state = GameState::Quitting;
            }
            _ => {}
        }
    }

    fn handle_playing_action(&mut self, action: GameAction) {
        if self.line_clear_timer.is_some() {
            return;
        }

        match action {
            GameAction::MoveLeft => self.try_move(-1, 0),
            GameAction::MoveRight => self.try_move(1, 0),
            GameAction::SoftDrop => self.soft_drop(),
            GameAction::HardDrop => self.hard_drop(),
            GameAction::RotateCW => self.try_rotate(true),
            GameAction::RotateCCW => self.try_rotate(false),
            GameAction::Hold => self.try_hold(),
            GameAction::Pause => self.pause(),
            GameAction::Quit => self.state = GameState::Quitting,
            GameAction::Restart => {}
        }
    }

    fn handle_paused_action(&mut self, action: GameAction) {
        match action {
            GameAction::Pause => self.resume(),
            GameAction::Quit => self.state = GameState::Quitting,
            GameAction::Restart => {
                self.resume();
                self.restart();
            }
            _ => {}
        }
    }

    fn handle_game_over_action(&mut self, action: GameAction) {
        match action {
            GameAction::Restart => self.restart(),
            GameAction::Quit => self.state = GameState::Quitting,
            _ => {}
        }
    }

    fn start_game(&mut self) {
        self.board.clear();
        self.piece_bag.reset();
        self.score.reset_full();
        self.hold_piece = None;
        self.can_hold = true;
        self.lock_timer = None;
        self.lock_resets = 0;
        self.line_clear_timer = None;
        self.clearing_rows.clear();
        self.last_clear_type = None;
        self.clear_display_time = None;
        self.last_was_tetris = false;
        self.input.reset();
        self.renderer.clear_effect();

        self.spawn_piece();
        self.last_gravity = Instant::now();
        self.state = GameState::Playing;
    }

    fn restart(&mut self) {
        self.start_game();
    }

    fn pause(&mut self) {
        self.state = GameState::Paused;
        self.pause_start = Some(Instant::now());
        self.input.reset();
    }

    fn resume(&mut self) {
        if let Some(start) = self.pause_start.take() {
            let pause_duration = start.elapsed();
            self.score.add_pause_duration(pause_duration);
            self.last_gravity += pause_duration;
            if let Some(ref mut timer) = self.lock_timer {
                *timer += pause_duration;
            }
        }
        self.state = GameState::Playing;
    }

    fn update(&mut self) {
        // Clear the last clear type display after 2 seconds
        if let Some(time) = self.clear_display_time {
            if time.elapsed() > Duration::from_secs(2) {
                self.last_clear_type = None;
                self.clear_display_time = None;
            }
        }

        // Handle line clear animation
        if let Some(timer) = self.line_clear_timer {
            // Update animation phase
            if self.last_animation_frame.elapsed() >= Duration::from_millis(ANIMATION_FRAME_MS) {
                self.animation_phase = (self.animation_phase + 1) % 6;
                self.last_animation_frame = Instant::now();
                self.renderer.set_effect(VisualEffect::LineClearFlash(self.animation_phase));
            }

            if timer.elapsed() >= LINE_CLEAR_DELAY {
                self.finish_line_clear();
            }
            return;
        }

        if self.current_piece.is_none() {
            self.spawn_piece();
            return;
        }

        self.apply_gravity();
        self.check_lock();
    }

    fn apply_gravity(&mut self) {
        let gravity_interval = get_gravity_interval(self.score.level());

        let effective_interval = if self.input.is_soft_drop_held() {
            gravity_interval / SOFT_DROP_FACTOR
        } else {
            gravity_interval
        };

        if self.last_gravity.elapsed() >= effective_interval {
            if self.try_move_internal(0, -1) {
                self.last_gravity = Instant::now();
                if self.is_on_ground() {
                    self.reset_lock_timer();
                }
            }
        }
    }

    fn check_lock(&mut self) {
        if !self.is_on_ground() {
            self.lock_timer = None;
            return;
        }

        if self.lock_timer.is_none() {
            self.lock_timer = Some(Instant::now());
        }

        if let Some(timer) = self.lock_timer {
            if timer.elapsed() >= LOCK_DELAY || self.lock_resets >= MAX_LOCK_RESETS {
                self.lock_piece();
            }
        }
    }

    fn is_on_ground(&self) -> bool {
        if let Some(ref piece) = self.current_piece {
            !self.board.can_move(piece, 0, -1)
        } else {
            false
        }
    }

    fn reset_lock_timer(&mut self) {
        if self.lock_resets < MAX_LOCK_RESETS {
            self.lock_timer = Some(Instant::now());
            self.lock_resets += 1;
        }
    }

    fn try_move(&mut self, dx: i32, dy: i32) {
        if self.try_move_internal(dx, dy) {
            if self.is_on_ground() {
                self.reset_lock_timer();
            }
        }
    }

    fn try_move_internal(&mut self, dx: i32, dy: i32) -> bool {
        if let Some(ref mut piece) = self.current_piece {
            if self.board.can_move(piece, dx, dy) {
                piece.move_by(dx, dy);
                return true;
            }
        }
        false
    }

    fn soft_drop(&mut self) {
        if self.try_move_internal(0, -1) {
            self.score.add_soft_drop_points(1);
            self.last_gravity = Instant::now();
        }
    }

    fn hard_drop(&mut self) {
        if let Some(ref mut piece) = self.current_piece {
            let ghost_y = self.board.get_ghost_y(piece);
            let distance = (piece.y - ghost_y) as u32;

            if distance > 0 {
                self.score.add_hard_drop_points(distance);
            }

            piece.y = ghost_y;
            self.lock_piece();
        }
    }

    fn try_rotate(&mut self, clockwise: bool) {
        if let Some(ref mut piece) = self.current_piece {
            let new_rotation = if clockwise {
                piece.rotation.rotate_cw()
            } else {
                piece.rotation.rotate_ccw()
            };

            if let Some((dx, dy)) = self.board.try_rotate(piece, new_rotation) {
                piece.x += dx;
                piece.y += dy;
                piece.rotation = new_rotation;

                if self.is_on_ground() {
                    self.reset_lock_timer();
                }
            }
        }
    }

    fn try_hold(&mut self) {
        if !self.can_hold {
            return;
        }

        if let Some(ref piece) = self.current_piece {
            let current_type = piece.piece_type;

            if let Some(held) = self.hold_piece {
                self.current_piece = Some(Tetromino::new(held));
            } else {
                self.spawn_piece();
            }

            self.hold_piece = Some(current_type);
            self.can_hold = false;
            self.lock_timer = None;
            self.lock_resets = 0;
        }
    }

    fn lock_piece(&mut self) {
        if let Some(piece) = self.current_piece.take() {
            let above_visible = self.board.lock_piece(&piece);
            self.score.record_piece_placed();

            if above_visible {
                self.state = GameState::GameOver;
                return;
            }

            let cleared = self.board.clear_lines();
            if !cleared.is_empty() {
                let lines = cleared.len() as u32;
                self.score.add_line_clear(lines);

                // Determine clear type
                let is_tetris = lines == 4;
                let clear_type = if is_tetris && self.last_was_tetris {
                    ClearType::BackToBackTetris
                } else {
                    match lines {
                        1 => ClearType::Single,
                        2 => ClearType::Double,
                        3 => ClearType::Triple,
                        4 => ClearType::Tetris,
                        _ => ClearType::Single,
                    }
                };

                self.last_was_tetris = is_tetris;
                self.last_clear_type = Some(clear_type);
                self.clear_display_time = Some(Instant::now());

                self.clearing_rows = cleared;
                self.line_clear_timer = Some(Instant::now());
                self.animation_phase = 0;
                self.last_animation_frame = Instant::now();
                self.renderer.set_effect(VisualEffect::LineClearFlash(0));
            } else {
                self.score.reset_combo();
                self.last_was_tetris = false;
            }

            self.can_hold = true;
            self.lock_timer = None;
            self.lock_resets = 0;
        }
    }

    fn finish_line_clear(&mut self) {
        self.line_clear_timer = None;
        self.clearing_rows.clear();
        self.renderer.clear_effect();
        self.spawn_piece();
    }

    fn spawn_piece(&mut self) {
        let piece_type = self.piece_bag.next();
        let piece = Tetromino::new(piece_type);

        if !self.board.can_place(&piece) {
            self.state = GameState::GameOver;
            return;
        }

        self.current_piece = Some(piece);
        self.last_gravity = Instant::now();
    }

    fn get_ghost_y(&self) -> Option<i32> {
        self.current_piece.as_ref().map(|p| self.board.get_ghost_y(p))
    }

    fn render(&mut self) -> std::io::Result<()> {
        let ghost_y = self.get_ghost_y();
        let next_pieces = self.piece_bag.peek(NEXT_PREVIEW_COUNT);
        let clear_type_str = self.last_clear_type.map(|ct| ct.name());

        self.renderer.render(
            &self.board,
            self.current_piece.as_ref(),
            ghost_y,
            &next_pieces,
            self.hold_piece,
            self.can_hold,
            &self.score,
            self.state,
            &self.clearing_rows,
            clear_type_str,
            self.score.combo(),
        )
    }

    pub fn state(&self) -> GameState {
        self.state
    }
}
