//! Non-blocking input handling with Delayed Auto-Shift (DAS).
//!
//! This module handles keyboard input for game controls, implementing
//! proper DAS and ARR timing for smooth piece movement.

use crate::constants::{ARR_DELAY, DAS_DELAY};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use std::time::{Duration, Instant};

/// Game actions that can be triggered by input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    /// Move piece left
    MoveLeft,
    /// Move piece right
    MoveRight,
    /// Soft drop (move down faster)
    SoftDrop,
    /// Hard drop (instant drop)
    HardDrop,
    /// Rotate clockwise
    RotateCW,
    /// Rotate counter-clockwise
    RotateCCW,
    /// Hold piece
    Hold,
    /// Pause/unpause game
    Pause,
    /// Quit game
    Quit,
    /// Restart game (when game over)
    Restart,
}

/// Tracks the state of a key for DAS timing.
#[derive(Debug, Clone)]
struct KeyState {
    /// Is the key currently held?
    pressed: bool,
    /// When was the key first pressed?
    press_time: Option<Instant>,
    /// When was the last auto-repeat triggered?
    last_repeat: Option<Instant>,
}

impl Default for KeyState {
    fn default() -> Self {
        Self {
            pressed: false,
            press_time: None,
            last_repeat: None,
        }
    }
}

impl KeyState {
    /// Mark key as pressed.
    fn press(&mut self) {
        if !self.pressed {
            self.pressed = true;
            self.press_time = Some(Instant::now());
            self.last_repeat = None;
        }
    }

    /// Mark key as released.
    fn release(&mut self) {
        self.pressed = false;
        self.press_time = None;
        self.last_repeat = None;
    }

    /// Check if auto-repeat should trigger.
    fn should_repeat(&mut self) -> bool {
        if !self.pressed {
            return false;
        }

        let Some(press_time) = self.press_time else {
            return false;
        };

        let now = Instant::now();
        let elapsed = now.duration_since(press_time);

        // Check if we've passed the initial DAS delay
        if elapsed < DAS_DELAY {
            return false;
        }

        // Check ARR timing
        if let Some(last) = self.last_repeat {
            if now.duration_since(last) >= ARR_DELAY {
                self.last_repeat = Some(now);
                return true;
            }
        } else {
            // First repeat after DAS delay
            self.last_repeat = Some(now);
            return true;
        }

        false
    }
}

/// Input handler with DAS support.
#[derive(Debug)]
pub struct InputHandler {
    /// State for left key
    left_state: KeyState,
    /// State for right key
    right_state: KeyState,
    /// State for soft drop
    down_state: KeyState,
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl InputHandler {
    /// Create a new input handler.
    pub fn new() -> Self {
        Self {
            left_state: KeyState::default(),
            right_state: KeyState::default(),
            down_state: KeyState::default(),
        }
    }

    /// Poll for input events and return any triggered actions.
    /// This is non-blocking and returns immediately if no input is available.
    pub fn poll(&mut self, timeout: Duration) -> Vec<GameAction> {
        let mut actions = Vec::new();

        // Poll for keyboard events
        if event::poll(timeout).unwrap_or(false) {
            if let Ok(Event::Key(key_event)) = event::read() {
                self.handle_key_event(key_event, &mut actions);
            }
        }

        // Check for auto-repeat on held keys
        self.check_auto_repeat(&mut actions);

        actions
    }

    /// Handle a key event.
    fn handle_key_event(&mut self, event: KeyEvent, actions: &mut Vec<GameAction>) {
        // Only process key press and repeat events
        match event.kind {
            KeyEventKind::Press => {
                self.handle_key_press(event, actions);
            }
            KeyEventKind::Release => {
                self.handle_key_release(event);
            }
            KeyEventKind::Repeat => {
                // Let our own DAS handle repeats
            }
        }
    }

    /// Handle a key press.
    fn handle_key_press(&mut self, event: KeyEvent, actions: &mut Vec<GameAction>) {
        match event.code {
            // Movement keys (track state for DAS)
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                if !self.left_state.pressed {
                    actions.push(GameAction::MoveLeft);
                }
                self.left_state.press();
            }
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                if !self.right_state.pressed {
                    actions.push(GameAction::MoveRight);
                }
                self.right_state.press();
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                if !self.down_state.pressed {
                    actions.push(GameAction::SoftDrop);
                }
                self.down_state.press();
            }

            // Instant actions (no DAS)
            KeyCode::Char(' ') => {
                actions.push(GameAction::HardDrop);
            }
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') | KeyCode::Char('x') | KeyCode::Char('X') => {
                actions.push(GameAction::RotateCW);
            }
            KeyCode::Char('z') | KeyCode::Char('Z') => {
                actions.push(GameAction::RotateCCW);
            }
            KeyCode::Char('c') | KeyCode::Char('C') => {
                actions.push(GameAction::Hold);
            }
            KeyCode::Char('p') | KeyCode::Char('P') | KeyCode::Esc => {
                actions.push(GameAction::Pause);
            }
            KeyCode::Char('q') | KeyCode::Char('Q') => {
                actions.push(GameAction::Quit);
            }
            KeyCode::Char('r') | KeyCode::Char('R') => {
                actions.push(GameAction::Restart);
            }

            _ => {}
        }
    }

    /// Handle a key release.
    fn handle_key_release(&mut self, event: KeyEvent) {
        match event.code {
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') => {
                self.left_state.release();
            }
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') => {
                self.right_state.release();
            }
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => {
                self.down_state.release();
            }
            _ => {}
        }
    }

    /// Check if any held keys should auto-repeat.
    fn check_auto_repeat(&mut self, actions: &mut Vec<GameAction>) {
        if self.left_state.should_repeat() {
            actions.push(GameAction::MoveLeft);
        }
        if self.right_state.should_repeat() {
            actions.push(GameAction::MoveRight);
        }
        if self.down_state.should_repeat() {
            actions.push(GameAction::SoftDrop);
        }
    }

    /// Check if soft drop is currently held.
    pub fn is_soft_drop_held(&self) -> bool {
        self.down_state.pressed
    }

    /// Reset all key states (useful when pausing/resuming).
    pub fn reset(&mut self) {
        self.left_state = KeyState::default();
        self.right_state = KeyState::default();
        self.down_state = KeyState::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_state_default() {
        let state = KeyState::default();
        assert!(!state.pressed);
        assert!(state.press_time.is_none());
        assert!(state.last_repeat.is_none());
    }

    #[test]
    fn test_key_press_release() {
        let mut state = KeyState::default();
        state.press();
        assert!(state.pressed);
        assert!(state.press_time.is_some());

        state.release();
        assert!(!state.pressed);
        assert!(state.press_time.is_none());
    }

    #[test]
    fn test_input_handler_new() {
        let handler = InputHandler::new();
        assert!(!handler.is_soft_drop_held());
    }

    #[test]
    fn test_input_handler_reset() {
        let mut handler = InputHandler::new();
        handler.down_state.press();
        assert!(handler.is_soft_drop_held());

        handler.reset();
        assert!(!handler.is_soft_drop_held());
    }
}
