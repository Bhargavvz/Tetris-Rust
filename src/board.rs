//! Game board (playfield) and collision detection.
//!
//! The board represents the playing field where tetrominoes fall and stack.
//! It handles collision detection, line clearing, and cell state management.

use crate::constants::{BOARD_TOTAL_HEIGHT, BOARD_VISIBLE_HEIGHT, BOARD_WIDTH};
use crate::tetromino::{RotationState, Tetromino, TetrominoType};

/// Represents a single cell on the board.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Empty cell
    Empty,
    /// Filled cell with a piece type (for coloring)
    Filled(TetrominoType),
}

impl Default for Cell {
    fn default() -> Self {
        Cell::Empty
    }
}

impl Cell {
    /// Check if the cell is empty.
    pub fn is_empty(self) -> bool {
        matches!(self, Cell::Empty)
    }

    /// Check if the cell is filled.
    pub fn is_filled(self) -> bool {
        matches!(self, Cell::Filled(_))
    }
}

/// The game board (playfield).
#[derive(Debug, Clone)]
pub struct Board {
    /// 2D grid of cells. Index as cells[y][x] where y=0 is bottom.
    cells: [[Cell; BOARD_WIDTH]; BOARD_TOTAL_HEIGHT],
}

impl Default for Board {
    fn default() -> Self {
        Self::new()
    }
}

impl Board {
    /// Create a new empty board.
    pub fn new() -> Self {
        Self {
            cells: [[Cell::Empty; BOARD_WIDTH]; BOARD_TOTAL_HEIGHT],
        }
    }

    /// Get the cell at a position.
    /// Returns None if out of bounds.
    pub fn get(&self, x: i32, y: i32) -> Option<Cell> {
        if self.in_bounds(x, y) {
            Some(self.cells[y as usize][x as usize])
        } else {
            None
        }
    }

    /// Set a cell at a position.
    /// Does nothing if out of bounds.
    pub fn set(&mut self, x: i32, y: i32, cell: Cell) {
        if self.in_bounds(x, y) {
            self.cells[y as usize][x as usize] = cell;
        }
    }

    /// Check if a position is within board bounds.
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < BOARD_WIDTH as i32 && y >= 0 && y < BOARD_TOTAL_HEIGHT as i32
    }

    /// Check if a position is within the visible area.
    pub fn in_visible_area(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < BOARD_WIDTH as i32 && y >= 0 && y < BOARD_VISIBLE_HEIGHT as i32
    }

    /// Check if a position is empty (can be occupied).
    /// Out-of-bounds positions (except above the board) are considered blocked.
    pub fn is_position_valid(&self, x: i32, y: i32) -> bool {
        // Allow positions above the board (for spawning)
        if y >= BOARD_TOTAL_HEIGHT as i32 {
            return x >= 0 && x < BOARD_WIDTH as i32;
        }

        // Check bounds and cell state
        if x < 0 || x >= BOARD_WIDTH as i32 || y < 0 {
            return false;
        }

        self.cells[y as usize][x as usize].is_empty()
    }

    /// Check if a tetromino can exist at its current position.
    pub fn can_place(&self, piece: &Tetromino) -> bool {
        for (x, y) in piece.get_cells() {
            if !self.is_position_valid(x, y) {
                return false;
            }
        }
        true
    }

    /// Check if a tetromino can be placed at a specific position and rotation.
    pub fn can_place_at(
        &self,
        piece: &Tetromino,
        x: i32,
        y: i32,
        rotation: RotationState,
    ) -> bool {
        for (cx, cy) in piece.get_cells_at(x, y, rotation) {
            if !self.is_position_valid(cx, cy) {
                return false;
            }
        }
        true
    }

    /// Check if a piece can move in a direction.
    pub fn can_move(&self, piece: &Tetromino, dx: i32, dy: i32) -> bool {
        for (x, y) in piece.get_cells() {
            if !self.is_position_valid(x + dx, y + dy) {
                return false;
            }
        }
        true
    }

    /// Try to rotate a piece with wall kicks.
    /// Returns the successful kick offset if rotation succeeded, None otherwise.
    pub fn try_rotate(
        &self,
        piece: &Tetromino,
        new_rotation: RotationState,
    ) -> Option<(i32, i32)> {
        let kicks = piece.get_kick_data(new_rotation);

        for &(dx, dy) in &kicks {
            if self.can_place_at(piece, piece.x + dx, piece.y + dy, new_rotation) {
                return Some((dx, dy));
            }
        }

        None
    }

    /// Lock a tetromino in place on the board.
    /// Returns true if any part of the piece is above the visible area (game over condition).
    pub fn lock_piece(&mut self, piece: &Tetromino) -> bool {
        let mut above_visible = false;
        let piece_type = piece.piece_type;

        for (x, y) in piece.get_cells() {
            if y >= BOARD_VISIBLE_HEIGHT as i32 {
                above_visible = true;
            }
            self.set(x, y, Cell::Filled(piece_type));
        }

        above_visible
    }

    /// Find the ghost piece position (where the piece would land).
    pub fn get_ghost_y(&self, piece: &Tetromino) -> i32 {
        let mut ghost_y = piece.y;

        while self.can_place_at(piece, piece.x, ghost_y - 1, piece.rotation) {
            ghost_y -= 1;
        }

        ghost_y
    }

    /// Check and clear completed lines.
    /// Returns a vector of row indices that were cleared (from bottom to top).
    pub fn clear_lines(&mut self) -> Vec<usize> {
        let mut cleared_rows = Vec::new();

        // Find all complete rows (from bottom to top)
        for y in 0..BOARD_TOTAL_HEIGHT {
            if self.is_row_complete(y) {
                cleared_rows.push(y);
            }
        }

        // Remove cleared rows and shift down
        // Process from top to bottom to maintain correct indices
        for &row in cleared_rows.iter().rev() {
            self.remove_row(row);
        }

        cleared_rows
    }

    /// Check if a row is completely filled.
    fn is_row_complete(&self, y: usize) -> bool {
        self.cells[y].iter().all(|cell| cell.is_filled())
    }

    /// Remove a row and shift all rows above down.
    fn remove_row(&mut self, row: usize) {
        // Shift all rows above down by one
        for y in row..BOARD_TOTAL_HEIGHT - 1 {
            self.cells[y] = self.cells[y + 1];
        }
        // Clear the top row
        self.cells[BOARD_TOTAL_HEIGHT - 1] = [Cell::Empty; BOARD_WIDTH];
    }

    /// Get a row for rendering.
    pub fn get_row(&self, y: usize) -> &[Cell; BOARD_WIDTH] {
        &self.cells[y]
    }

    /// Check if the top rows (spawn area) are blocked.
    pub fn is_topped_out(&self) -> bool {
        for y in BOARD_VISIBLE_HEIGHT..BOARD_TOTAL_HEIGHT {
            for x in 0..BOARD_WIDTH {
                if self.cells[y][x].is_filled() {
                    return true;
                }
            }
        }
        false
    }

    /// Clear the entire board.
    pub fn clear(&mut self) {
        self.cells = [[Cell::Empty; BOARD_WIDTH]; BOARD_TOTAL_HEIGHT];
    }

    /// Get the height of the stack at a specific column.
    pub fn get_column_height(&self, x: usize) -> usize {
        for y in (0..BOARD_TOTAL_HEIGHT).rev() {
            if self.cells[y][x].is_filled() {
                return y + 1;
            }
        }
        0
    }

    /// Get the highest point in the stack.
    pub fn get_max_height(&self) -> usize {
        (0..BOARD_WIDTH)
            .map(|x| self.get_column_height(x))
            .max()
            .unwrap_or(0)
    }

    /// Count the number of holes (empty cells with filled cells above).
    pub fn count_holes(&self) -> usize {
        let mut holes = 0;
        for x in 0..BOARD_WIDTH {
            let mut found_filled = false;
            for y in (0..BOARD_TOTAL_HEIGHT).rev() {
                if self.cells[y][x].is_filled() {
                    found_filled = true;
                } else if found_filled {
                    holes += 1;
                }
            }
        }
        holes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_board_is_empty() {
        let board = Board::new();
        for y in 0..BOARD_TOTAL_HEIGHT {
            for x in 0..BOARD_WIDTH {
                assert!(board.get(x as i32, y as i32).unwrap().is_empty());
            }
        }
    }

    #[test]
    fn test_set_and_get() {
        let mut board = Board::new();
        board.set(5, 10, Cell::Filled(TetrominoType::I));
        assert!(board.get(5, 10).unwrap().is_filled());
    }

    #[test]
    fn test_bounds_checking() {
        let board = Board::new();
        assert!(board.in_bounds(0, 0));
        assert!(board.in_bounds(9, 23));
        assert!(!board.in_bounds(-1, 0));
        assert!(!board.in_bounds(10, 0));
        assert!(!board.in_bounds(0, -1));
        assert!(!board.in_bounds(0, 24));
    }

    #[test]
    fn test_position_valid() {
        let mut board = Board::new();
        assert!(board.is_position_valid(5, 5));
        board.set(5, 5, Cell::Filled(TetrominoType::T));
        assert!(!board.is_position_valid(5, 5));
    }

    #[test]
    fn test_line_clear() {
        let mut board = Board::new();
        // Fill bottom row
        for x in 0..BOARD_WIDTH {
            board.set(x as i32, 0, Cell::Filled(TetrominoType::I));
        }
        let cleared = board.clear_lines();
        assert_eq!(cleared.len(), 1);
        assert!(board.get(0, 0).unwrap().is_empty());
    }

    #[test]
    fn test_ghost_position() {
        let board = Board::new();
        let piece = Tetromino::new(TetrominoType::I);
        let ghost_y = board.get_ghost_y(&piece);
        assert_eq!(ghost_y, 0); // Should drop to bottom
    }

    #[test]
    fn test_lock_piece() {
        let mut board = Board::new();
        let mut piece = Tetromino::new(TetrominoType::O);
        piece.y = 0;
        board.lock_piece(&piece);
        // O piece at y=0 should fill some cells
        assert!(board.get(piece.x, 0).unwrap().is_filled());
    }
}
