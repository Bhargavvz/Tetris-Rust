//! Tetromino piece definitions with Super Rotation System (SRS).
//!
//! This module defines all seven canonical Tetris pieces with their
//! rotation states and wall kick data for the SRS rotation system.

use crate::constants::{DEFAULT_SPAWN_X, O_SPAWN_X, SPAWN_Y};

/// The seven types of tetromino pieces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TetrominoType {
    I, // Cyan - long bar
    O, // Yellow - square
    T, // Purple - T-shape
    S, // Green - S-shape
    Z, // Red - Z-shape
    J, // Blue - J-shape
    L, // Orange - L-shape
}

impl TetrominoType {
    /// Returns all tetromino types in standard order.
    pub const ALL: [TetrominoType; 7] = [
        TetrominoType::I,
        TetrominoType::O,
        TetrominoType::T,
        TetrominoType::S,
        TetrominoType::Z,
        TetrominoType::J,
        TetrominoType::L,
    ];

    /// Get the color index for this piece type (0-6).
    pub const fn color_index(self) -> usize {
        match self {
            TetrominoType::I => 0,
            TetrominoType::O => 1,
            TetrominoType::T => 2,
            TetrominoType::S => 3,
            TetrominoType::Z => 4,
            TetrominoType::J => 5,
            TetrominoType::L => 6,
        }
    }

    /// Get the spawn X position for this piece type.
    pub const fn spawn_x(self) -> i32 {
        match self {
            TetrominoType::O => O_SPAWN_X,
            _ => DEFAULT_SPAWN_X,
        }
    }

    /// Get the shape data for all 4 rotation states.
    /// Returns array of 4 rotation states, each containing relative (x, y) offsets from pivot.
    pub const fn shapes(self) -> [[(i32, i32); 4]; 4] {
        match self {
            TetrominoType::I => I_SHAPES,
            TetrominoType::O => O_SHAPES,
            TetrominoType::T => T_SHAPES,
            TetrominoType::S => S_SHAPES,
            TetrominoType::Z => Z_SHAPES,
            TetrominoType::J => J_SHAPES,
            TetrominoType::L => L_SHAPES,
        }
    }
}

/// Rotation state indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotationState {
    Spawn = 0, // 0 - Initial spawn orientation
    Right = 1, // R - Clockwise from spawn
    Two = 2,   // 2 - 180° from spawn
    Left = 3,  // L - Counter-clockwise from spawn
}

impl RotationState {
    /// Rotate clockwise to the next state.
    pub const fn rotate_cw(self) -> Self {
        match self {
            RotationState::Spawn => RotationState::Right,
            RotationState::Right => RotationState::Two,
            RotationState::Two => RotationState::Left,
            RotationState::Left => RotationState::Spawn,
        }
    }

    /// Rotate counter-clockwise to the previous state.
    pub const fn rotate_ccw(self) -> Self {
        match self {
            RotationState::Spawn => RotationState::Left,
            RotationState::Right => RotationState::Spawn,
            RotationState::Two => RotationState::Right,
            RotationState::Left => RotationState::Two,
        }
    }

    /// Get index for array access.
    pub const fn index(self) -> usize {
        self as usize
    }
}

// ============================================================================
// SHAPE DEFINITIONS
// Each shape is defined as 4 relative (x, y) positions from the piece origin.
// All 4 rotation states are pre-computed for efficiency.
// ============================================================================

/// I-piece shapes (cyan long bar)
/// ```
/// State 0:    State R:    State 2:    State L:
/// ....        ..#.        ....        .#..
/// ####        ..#.        ....        .#..
/// ....        ..#.        ####        .#..
/// ....        ..#.        ....        .#..
/// ```
const I_SHAPES: [[(i32, i32); 4]; 4] = [
    // State 0 (spawn)
    [(0, 0), (1, 0), (2, 0), (3, 0)],
    // State R (CW)
    [(2, 1), (2, 0), (2, -1), (2, -2)],
    // State 2 (180°)
    [(0, -1), (1, -1), (2, -1), (3, -1)],
    // State L (CCW)
    [(1, 1), (1, 0), (1, -1), (1, -2)],
];

/// O-piece shapes (yellow square) - no rotation
/// ```
/// ##
/// ##
/// ```
const O_SHAPES: [[(i32, i32); 4]; 4] = [
    [(0, 0), (1, 0), (0, -1), (1, -1)],
    [(0, 0), (1, 0), (0, -1), (1, -1)],
    [(0, 0), (1, 0), (0, -1), (1, -1)],
    [(0, 0), (1, 0), (0, -1), (1, -1)],
];

/// T-piece shapes (purple)
/// ```
/// State 0:    State R:    State 2:    State L:
/// .#.         .#.         ...         .#.
/// ###         .##         ###         ##.
/// ...         .#.         .#.         .#.
/// ```
const T_SHAPES: [[(i32, i32); 4]; 4] = [
    // State 0 (spawn)
    [(1, 0), (0, -1), (1, -1), (2, -1)],
    // State R (CW)
    [(1, 0), (1, -1), (2, -1), (1, -2)],
    // State 2 (180°)
    [(0, -1), (1, -1), (2, -1), (1, -2)],
    // State L (CCW)
    [(1, 0), (0, -1), (1, -1), (1, -2)],
];

/// S-piece shapes (green)
/// ```
/// State 0:    State R:    State 2:    State L:
/// .##         .#.         ...         #..
/// ##.         .##         .##         ##.
/// ...         ..#         ##.         .#.
/// ```
const S_SHAPES: [[(i32, i32); 4]; 4] = [
    // State 0 (spawn)
    [(1, 0), (2, 0), (0, -1), (1, -1)],
    // State R (CW)
    [(1, 0), (1, -1), (2, -1), (2, -2)],
    // State 2 (180°)
    [(1, -1), (2, -1), (0, -2), (1, -2)],
    // State L (CCW)
    [(0, 0), (0, -1), (1, -1), (1, -2)],
];

/// Z-piece shapes (red)
/// ```
/// State 0:    State R:    State 2:    State L:
/// ##.         ..#         ...         .#.
/// .##         .##         ##.         ##.
/// ...         .#.         .##         #..
/// ```
const Z_SHAPES: [[(i32, i32); 4]; 4] = [
    // State 0 (spawn)
    [(0, 0), (1, 0), (1, -1), (2, -1)],
    // State R (CW)
    [(2, 0), (1, -1), (2, -1), (1, -2)],
    // State 2 (180°)
    [(0, -1), (1, -1), (1, -2), (2, -2)],
    // State L (CCW)
    [(1, 0), (0, -1), (1, -1), (0, -2)],
];

/// J-piece shapes (blue)
/// ```
/// State 0:    State R:    State 2:    State L:
/// #..         .##         ...         .#.
/// ###         .#.         ###         .#.
/// ...         .#.         ..#         ##.
/// ```
const J_SHAPES: [[(i32, i32); 4]; 4] = [
    // State 0 (spawn)
    [(0, 0), (0, -1), (1, -1), (2, -1)],
    // State R (CW)
    [(1, 0), (2, 0), (1, -1), (1, -2)],
    // State 2 (180°)
    [(0, -1), (1, -1), (2, -1), (2, -2)],
    // State L (CCW)
    [(1, 0), (1, -1), (0, -2), (1, -2)],
];

/// L-piece shapes (orange)
/// ```
/// State 0:    State R:    State 2:    State L:
/// ..#         .#.         ...         ##.
/// ###         .#.         ###         .#.
/// ...         .##         #..         .#.
/// ```
const L_SHAPES: [[(i32, i32); 4]; 4] = [
    // State 0 (spawn)
    [(2, 0), (0, -1), (1, -1), (2, -1)],
    // State R (CW)
    [(1, 0), (1, -1), (1, -2), (2, -2)],
    // State 2 (180°)
    [(0, -1), (1, -1), (2, -1), (0, -2)],
    // State L (CCW)
    [(0, 0), (1, 0), (1, -1), (1, -2)],
];

// ============================================================================
// WALL KICK DATA (Super Rotation System)
// ============================================================================

/// Wall kick offsets for J, L, S, T, Z pieces.
/// Index by: [from_state][to_state] -> array of 5 (dx, dy) kick tests
/// Only valid transitions are populated (CW and CCW rotations).
const JLSTZ_KICKS: [[[(i32, i32); 5]; 4]; 4] = [
    // From State 0
    [
        [(0, 0); 5],                                    // 0->0 (invalid)
        [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],  // 0->R (CW)
        [(0, 0); 5],                                    // 0->2 (invalid)
        [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],     // 0->L (CCW)
    ],
    // From State R
    [
        [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],      // R->0 (CCW)
        [(0, 0); 5],                                    // R->R (invalid)
        [(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],      // R->2 (CW)
        [(0, 0); 5],                                    // R->L (invalid)
    ],
    // From State 2
    [
        [(0, 0); 5],                                    // 2->0 (invalid)
        [(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],  // 2->R (CCW)
        [(0, 0); 5],                                    // 2->2 (invalid)
        [(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],     // 2->L (CW)
    ],
    // From State L
    [
        [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],   // L->0 (CW)
        [(0, 0); 5],                                    // L->R (invalid)
        [(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],   // L->2 (CCW)
        [(0, 0); 5],                                    // L->L (invalid)
    ],
];

/// Wall kick offsets for I piece (special kicks).
const I_KICKS: [[[(i32, i32); 5]; 4]; 4] = [
    // From State 0
    [
        [(0, 0); 5],                                    // 0->0 (invalid)
        [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],    // 0->R (CW)
        [(0, 0); 5],                                    // 0->2 (invalid)
        [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],    // 0->L (CCW)
    ],
    // From State R
    [
        [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],    // R->0 (CCW)
        [(0, 0); 5],                                    // R->R (invalid)
        [(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],    // R->2 (CW)
        [(0, 0); 5],                                    // R->L (invalid)
    ],
    // From State 2
    [
        [(0, 0); 5],                                    // 2->0 (invalid)
        [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],    // 2->R (CCW)
        [(0, 0); 5],                                    // 2->2 (invalid)
        [(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],    // 2->L (CW)
    ],
    // From State L
    [
        [(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],    // L->0 (CW)
        [(0, 0); 5],                                    // L->R (invalid)
        [(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],    // L->2 (CCW)
        [(0, 0); 5],                                    // L->L (invalid)
    ],
];

/// A tetromino piece with position and rotation state.
#[derive(Debug, Clone)]
pub struct Tetromino {
    /// The type of piece
    pub piece_type: TetrominoType,
    /// X position (column) of the piece origin
    pub x: i32,
    /// Y position (row) of the piece origin
    pub y: i32,
    /// Current rotation state
    pub rotation: RotationState,
}

impl Tetromino {
    /// Create a new tetromino at spawn position.
    pub fn new(piece_type: TetrominoType) -> Self {
        Self {
            piece_type,
            x: piece_type.spawn_x(),
            y: SPAWN_Y,
            rotation: RotationState::Spawn,
        }
    }

    /// Get the absolute positions of all 4 cells of this piece.
    pub fn get_cells(&self) -> [(i32, i32); 4] {
        let shapes = self.piece_type.shapes();
        let offsets = shapes[self.rotation.index()];
        [
            (self.x + offsets[0].0, self.y + offsets[0].1),
            (self.x + offsets[1].0, self.y + offsets[1].1),
            (self.x + offsets[2].0, self.y + offsets[2].1),
            (self.x + offsets[3].0, self.y + offsets[3].1),
        ]
    }

    /// Get the cells if the piece were at a specific position and rotation.
    pub fn get_cells_at(&self, x: i32, y: i32, rotation: RotationState) -> [(i32, i32); 4] {
        let shapes = self.piece_type.shapes();
        let offsets = shapes[rotation.index()];
        [
            (x + offsets[0].0, y + offsets[0].1),
            (x + offsets[1].0, y + offsets[1].1),
            (x + offsets[2].0, y + offsets[2].1),
            (x + offsets[3].0, y + offsets[3].1),
        ]
    }

    /// Move the piece by a delta.
    pub fn move_by(&mut self, dx: i32, dy: i32) {
        self.x += dx;
        self.y += dy;
    }

    /// Get the wall kick tests for a rotation.
    /// Returns array of 5 (dx, dy) offsets to test.
    pub fn get_kick_data(&self, new_rotation: RotationState) -> [(i32, i32); 5] {
        let from = self.rotation.index();
        let to = new_rotation.index();

        match self.piece_type {
            TetrominoType::O => [(0, 0); 5], // O piece doesn't kick
            TetrominoType::I => I_KICKS[from][to],
            _ => JLSTZ_KICKS[from][to],
        }
    }

    /// Get the color index for this piece.
    pub fn color_index(&self) -> usize {
        self.piece_type.color_index()
    }

    /// Create a copy with a different rotation state.
    pub fn with_rotation(&self, rotation: RotationState) -> Self {
        Self {
            piece_type: self.piece_type,
            x: self.x,
            y: self.y,
            rotation,
        }
    }

    /// Create a copy at a different position.
    pub fn with_position(&self, x: i32, y: i32) -> Self {
        Self {
            piece_type: self.piece_type,
            x,
            y,
            rotation: self.rotation,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tetromino_spawn_positions() {
        assert_eq!(TetrominoType::I.spawn_x(), DEFAULT_SPAWN_X);
        assert_eq!(TetrominoType::O.spawn_x(), O_SPAWN_X);
        assert_eq!(TetrominoType::T.spawn_x(), DEFAULT_SPAWN_X);
    }

    #[test]
    fn test_rotation_cycle() {
        let mut state = RotationState::Spawn;
        state = state.rotate_cw();
        assert_eq!(state, RotationState::Right);
        state = state.rotate_cw();
        assert_eq!(state, RotationState::Two);
        state = state.rotate_cw();
        assert_eq!(state, RotationState::Left);
        state = state.rotate_cw();
        assert_eq!(state, RotationState::Spawn);
    }

    #[test]
    fn test_rotation_ccw_cycle() {
        let mut state = RotationState::Spawn;
        state = state.rotate_ccw();
        assert_eq!(state, RotationState::Left);
        state = state.rotate_ccw();
        assert_eq!(state, RotationState::Two);
        state = state.rotate_ccw();
        assert_eq!(state, RotationState::Right);
        state = state.rotate_ccw();
        assert_eq!(state, RotationState::Spawn);
    }

    #[test]
    fn test_i_piece_cells() {
        let piece = Tetromino::new(TetrominoType::I);
        let cells = piece.get_cells();
        // I-piece at spawn should be horizontal
        assert_eq!(cells[0].1, cells[1].1); // Same Y
        assert_eq!(cells[1].1, cells[2].1);
        assert_eq!(cells[2].1, cells[3].1);
    }

    #[test]
    fn test_o_piece_no_rotation() {
        let shapes = TetrominoType::O.shapes();
        // All rotation states should be identical for O piece
        assert_eq!(shapes[0], shapes[1]);
        assert_eq!(shapes[1], shapes[2]);
        assert_eq!(shapes[2], shapes[3]);
    }

    #[test]
    fn test_color_indices() {
        for (i, piece_type) in TetrominoType::ALL.iter().enumerate() {
            assert_eq!(piece_type.color_index(), i);
        }
    }
}
