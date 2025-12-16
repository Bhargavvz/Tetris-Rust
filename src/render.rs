//! Terminal rendering engine with animations and effects.
//!
//! Handles all terminal output using crossterm, implementing double-buffered
//! rendering for flicker-free display with visual effects.

use crate::board::{Board, Cell};
use crate::constants::{
    BOARD_VISIBLE_HEIGHT, BOARD_WIDTH, CELL_EMPTY, CELL_FILLED, CELL_GHOST, CELL_WIDTH,
    CLEAR_FLASH_COLOR, GHOST_COLOR, HIGHLIGHT_COLOR, MIN_TERMINAL_HEIGHT, MIN_TERMINAL_WIDTH,
    NEXT_PREVIEW_COUNT, PIECE_COLORS, PIECE_COLORS_BRIGHT, PLAYFIELD_X_OFFSET, PLAYFIELD_Y_OFFSET,
};
use crate::game::GameState;
use crate::scoring::ScoreManager;
use crate::tetromino::{Tetromino, TetrominoType};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    execute, queue,
    style::{Attribute, Color, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Stdout, Write};

/// ASCII art for the title
const TITLE_ART: [&str; 6] = [
    "╔════╦═══╦════╦═══╦══╦═══╗",
    "║ ╔╗ ║ ══╣ ╔╗ ║ ╔═╩╗ ║ ══╣",
    "║ ║║ ║ ══╣ ╚╝ ║ ║  ║ ║ ══╣",
    "║ ║║ ║ ══╣ ╔╗ ║ ║  ║ ╠══ ║",
    "║ ╚╝ ║ ══╣ ║║ ║ ╚═╗║ ║ ══║",
    "╚════╩═══╩═╝╚═╩═══╩══╩═══╝",
];

/// Box drawing characters for borders.
mod box_chars {
    pub const TOP_LEFT: &str = "╔";
    pub const TOP_RIGHT: &str = "╗";
    pub const BOTTOM_LEFT: &str = "╚";
    pub const BOTTOM_RIGHT: &str = "╝";
    pub const HORIZONTAL: &str = "═";
    pub const VERTICAL: &str = "║";
}

/// Simple box drawing for info panels.
mod simple_box {
    pub const TOP_LEFT: &str = "┌";
    pub const TOP_RIGHT: &str = "┐";
    pub const BOTTOM_LEFT: &str = "└";
    pub const BOTTOM_RIGHT: &str = "┘";
    pub const HORIZONTAL: &str = "─";
    pub const VERTICAL: &str = "│";
}

/// Visual effect types for rendering.
#[derive(Debug, Clone, Copy)]
pub enum VisualEffect {
    None,
    LineClearFlash(u8), // Phase 0-3
}

/// Terminal renderer with enhanced visuals.
pub struct Renderer {
    stdout: Stdout,
    /// Width of the playfield in characters
    playfield_char_width: u16,
    /// Height of the playfield in characters
    playfield_char_height: u16,
    /// Current visual effect
    effect: VisualEffect,
    /// Animation frame counter
    frame_counter: u32,
}

impl Renderer {
    /// Create a new renderer and initialize the terminal.
    pub fn new() -> io::Result<Self> {
        let mut stdout = io::stdout();

        // Enter alternate screen and enable raw mode
        execute!(stdout, EnterAlternateScreen, Hide, Clear(ClearType::All))?;
        terminal::enable_raw_mode()?;

        Ok(Self {
            stdout,
            playfield_char_width: (BOARD_WIDTH * CELL_WIDTH) as u16,
            playfield_char_height: BOARD_VISIBLE_HEIGHT as u16,
            effect: VisualEffect::None,
            frame_counter: 0,
        })
    }

    /// Check if the terminal is large enough.
    pub fn check_terminal_size(&self) -> io::Result<bool> {
        let (width, height) = terminal::size()?;
        Ok(width >= MIN_TERMINAL_WIDTH && height >= MIN_TERMINAL_HEIGHT)
    }

    /// Set the current visual effect.
    pub fn set_effect(&mut self, effect: VisualEffect) {
        self.effect = effect;
    }

    /// Clear the effect.
    pub fn clear_effect(&mut self) {
        self.effect = VisualEffect::None;
    }

    /// Render a complete game frame.
    pub fn render(
        &mut self,
        board: &Board,
        current_piece: Option<&Tetromino>,
        ghost_y: Option<i32>,
        next_pieces: &[TetrominoType],
        hold_piece: Option<TetrominoType>,
        can_hold: bool,
        score: &ScoreManager,
        state: GameState,
        clearing_rows: &[usize],
        last_clear_type: Option<&str>,
        combo: u32,
    ) -> io::Result<()> {
        self.frame_counter = self.frame_counter.wrapping_add(1);

        queue!(self.stdout, MoveTo(0, 0))?;

        // Render playfield
        self.render_playfield(board, current_piece, ghost_y, clearing_rows)?;

        // Render side panel
        let panel_x = PLAYFIELD_X_OFFSET + self.playfield_char_width + 4;
        self.render_next_pieces(panel_x, next_pieces)?;
        self.render_hold_piece(panel_x, hold_piece, can_hold)?;
        self.render_score_panel(panel_x, score, last_clear_type, combo)?;
        self.render_stats(panel_x, score)?;

        // Render controls at bottom
        self.render_controls()?;

        // Render state-specific overlays
        match state {
            GameState::Paused => self.render_pause_overlay()?,
            GameState::GameOver => self.render_game_over_overlay(score)?,
            GameState::Menu => self.render_menu()?,
            _ => {}
        }

        self.stdout.flush()?;
        Ok(())
    }

    /// Render the playfield with border and effects.
    fn render_playfield(
        &mut self,
        board: &Board,
        current_piece: Option<&Tetromino>,
        ghost_y: Option<i32>,
        clearing_rows: &[usize],
    ) -> io::Result<()> {
        let x_off = PLAYFIELD_X_OFFSET;
        let y_off = PLAYFIELD_Y_OFFSET;

        // Draw top border
        queue!(
            self.stdout,
            MoveTo(x_off, y_off),
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 140 }),
            Print(box_chars::TOP_LEFT)
        )?;

        for i in 0..self.playfield_char_width {
            let color = if (i / 2) % 2 == 0 {
                Color::Rgb { r: 80, g: 80, b: 120 }
            } else {
                Color::Rgb { r: 60, g: 60, b: 100 }
            };
            queue!(self.stdout, SetForegroundColor(color), Print(box_chars::HORIZONTAL))?;
        }
        queue!(
            self.stdout,
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 140 }),
            Print(box_chars::TOP_RIGHT)
        )?;

        // Get ghost piece cells
        let ghost_cells: Vec<(i32, i32)> = if let (Some(piece), Some(gy)) = (current_piece, ghost_y) {
            if gy != piece.y {
                piece.get_cells_at(piece.x, gy, piece.rotation).to_vec()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        // Get current piece cells
        let piece_cells: Vec<(i32, i32, usize)> = current_piece
            .map(|p| {
                p.get_cells()
                    .iter()
                    .map(|&(x, y)| (x, y, p.color_index()))
                    .collect()
            })
            .unwrap_or_default();

        let flash_phase = match self.effect {
            VisualEffect::LineClearFlash(phase) => Some(phase),
            _ => None,
        };

        // Draw rows
        for screen_row in 0..BOARD_VISIBLE_HEIGHT {
            let game_row = (BOARD_VISIBLE_HEIGHT - 1 - screen_row) as i32;
            let is_clearing = clearing_rows.contains(&(game_row as usize));

            let border_color = self.get_border_color(screen_row);
            queue!(
                self.stdout,
                MoveTo(x_off, y_off + 1 + screen_row as u16),
                SetForegroundColor(border_color),
                Print(box_chars::VERTICAL)
            )?;

            for game_col in 0..BOARD_WIDTH as i32 {
                if is_clearing {
                    if let Some(phase) = flash_phase {
                        self.render_clearing_cell(phase, game_col)?;
                    } else {
                        queue!(
                            self.stdout,
                            SetForegroundColor(Color::White),
                            SetBackgroundColor(Color::White),
                            Print("  "),
                            SetBackgroundColor(Color::Reset)
                        )?;
                    }
                    continue;
                }

                let piece_cell = piece_cells
                    .iter()
                    .find(|&&(px, py, _)| px == game_col && py == game_row);

                let is_ghost = ghost_cells.iter().any(|&(gx, gy)| gx == game_col && gy == game_row);

                if let Some(&(_, _, color_idx)) = piece_cell {
                    let color = PIECE_COLORS_BRIGHT[color_idx];
                    queue!(
                        self.stdout,
                        SetForegroundColor(Color::Rgb { r: color.0, g: color.1, b: color.2 }),
                        Print(CELL_FILLED)
                    )?;
                } else if is_ghost {
                    queue!(
                        self.stdout,
                        SetForegroundColor(Color::Rgb {
                            r: GHOST_COLOR.0,
                            g: GHOST_COLOR.1,
                            b: GHOST_COLOR.2
                        }),
                        Print(CELL_GHOST)
                    )?;
                } else {
                    match board.get(game_col, game_row) {
                        Some(Cell::Filled(piece_type)) => {
                            let color = PIECE_COLORS[piece_type.color_index()];
                            queue!(
                                self.stdout,
                                SetForegroundColor(Color::Rgb { r: color.0, g: color.1, b: color.2 }),
                                Print(CELL_FILLED)
                            )?;
                        }
                        _ => {
                            let grid_char = if (game_col + game_row) % 2 == 0 { "· " } else { "  " };
                            queue!(
                                self.stdout,
                                SetForegroundColor(Color::Rgb { r: 30, g: 30, b: 40 }),
                                Print(grid_char)
                            )?;
                        }
                    }
                }
            }

            queue!(self.stdout, SetForegroundColor(border_color), Print(box_chars::VERTICAL))?;
        }

        // Bottom border
        queue!(
            self.stdout,
            MoveTo(x_off, y_off + 1 + self.playfield_char_height),
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 140 }),
            Print(box_chars::BOTTOM_LEFT)
        )?;
        for i in 0..self.playfield_char_width {
            let color = if (i / 2) % 2 == 0 {
                Color::Rgb { r: 80, g: 80, b: 120 }
            } else {
                Color::Rgb { r: 60, g: 60, b: 100 }
            };
            queue!(self.stdout, SetForegroundColor(color), Print(box_chars::HORIZONTAL))?;
        }
        queue!(
            self.stdout,
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 140 }),
            Print(box_chars::BOTTOM_RIGHT),
            ResetColor
        )?;

        Ok(())
    }

    fn get_border_color(&self, row: usize) -> Color {
        let intensity = 60 + ((BOARD_VISIBLE_HEIGHT - row) * 3) as u8;
        Color::Rgb { r: intensity / 2, g: intensity / 2, b: intensity }
    }

    fn render_clearing_cell(&mut self, phase: u8, col: i32) -> io::Result<()> {
        let effect_col = (col as u8 + phase * 2) % 4;
        let (r, g, b) = match effect_col {
            0 => CLEAR_FLASH_COLOR,
            1 => (200, 200, 255),
            2 => (150, 150, 200),
            _ => (100, 100, 150),
        };
        queue!(self.stdout, SetForegroundColor(Color::Rgb { r, g, b }), Print("▓▓"))?;
        Ok(())
    }

    fn render_next_pieces(&mut self, x: u16, next_pieces: &[TetrominoType]) -> io::Result<()> {
        let y = PLAYFIELD_Y_OFFSET;
        let height = 2 + NEXT_PREVIEW_COUNT as u16 * 3;

        self.draw_panel(x, y, 10, height, "NEXT", Color::Cyan)?;

        for (i, &piece_type) in next_pieces.iter().take(NEXT_PREVIEW_COUNT).enumerate() {
            let piece_y = y + 2 + (i as u16 * 3);
            if i == 0 {
                self.render_mini_piece_bright(x + 2, piece_y, piece_type)?;
            } else {
                self.render_mini_piece(x + 2, piece_y, piece_type)?;
            }
        }

        Ok(())
    }

    fn render_hold_piece(&mut self, x: u16, hold: Option<TetrominoType>, can_hold: bool) -> io::Result<()> {
        let y = PLAYFIELD_Y_OFFSET + 2 + NEXT_PREVIEW_COUNT as u16 * 3 + 1;
        let title_color = if can_hold { Color::Cyan } else { Color::DarkGrey };
        self.draw_panel(x, y, 10, 5, "HOLD", title_color)?;

        if let Some(piece_type) = hold {
            if can_hold {
                self.render_mini_piece(x + 2, y + 2, piece_type)?;
            } else {
                self.render_mini_piece_dim(x + 2, y + 2, piece_type)?;
            }
        }

        Ok(())
    }

    fn render_score_panel(
        &mut self,
        x: u16,
        score: &ScoreManager,
        last_clear_type: Option<&str>,
        combo: u32,
    ) -> io::Result<()> {
        let y = PLAYFIELD_Y_OFFSET + 2 + NEXT_PREVIEW_COUNT as u16 * 3 + 7;
        self.draw_panel(x, y, 10, 9, "SCORE", Color::Yellow)?;

        queue!(
            self.stdout,
            MoveTo(x + 1, y + 2),
            SetForegroundColor(Color::Rgb {
                r: HIGHLIGHT_COLOR.0,
                g: HIGHLIGHT_COLOR.1,
                b: HIGHLIGHT_COLOR.2
            }),
            SetAttribute(Attribute::Bold),
            Print(format!("{:>8}", score.score())),
            SetAttribute(Attribute::Reset)
        )?;

        let level_color = self.get_level_color(score.level());
        queue!(
            self.stdout,
            MoveTo(x + 1, y + 4),
            SetForegroundColor(Color::DarkGrey),
            Print("LVL "),
            SetForegroundColor(level_color),
            Print(format!("{:>4}", score.level()))
        )?;

        queue!(
            self.stdout,
            MoveTo(x + 1, y + 5),
            SetForegroundColor(Color::DarkGrey),
            Print("LNS "),
            SetForegroundColor(Color::White),
            Print(format!("{:>4}", score.lines_cleared()))
        )?;

        if let Some(clear_type) = last_clear_type {
            let clear_color = match clear_type {
                "TETRIS" | "B2B TETRIS" => Color::Rgb { r: 255, g: 215, b: 0 },
                "TRIPLE" => Color::Rgb { r: 255, g: 100, b: 255 },
                _ => Color::White,
            };
            queue!(
                self.stdout,
                MoveTo(x + 1, y + 7),
                SetForegroundColor(clear_color),
                SetAttribute(Attribute::Bold),
                Print(format!("{:^8}", clear_type)),
                SetAttribute(Attribute::Reset)
            )?;
        } else {
            queue!(self.stdout, MoveTo(x + 1, y + 7), Print("        "))?;
        }

        if combo > 1 {
            queue!(
                self.stdout,
                MoveTo(x + 1, y + 8),
                SetForegroundColor(Color::Rgb { r: 255, g: 150, b: 50 }),
                Print(format!("COMBO x{}", combo - 1))
            )?;
        } else {
            queue!(self.stdout, MoveTo(x + 1, y + 8), SetForegroundColor(Color::Black), Print("        "))?;
        }

        Ok(())
    }

    fn render_stats(&mut self, x: u16, score: &ScoreManager) -> io::Result<()> {
        let y = PLAYFIELD_Y_OFFSET + 2 + NEXT_PREVIEW_COUNT as u16 * 3 + 17;
        self.draw_panel(x, y, 10, 6, "TIME", Color::Magenta)?;

        queue!(
            self.stdout,
            MoveTo(x + 2, y + 2),
            SetForegroundColor(Color::White),
            Print(format!(" {} ", score.formatted_play_time()))
        )?;

        let ppm = score.pieces_per_minute();
        queue!(
            self.stdout,
            MoveTo(x + 1, y + 4),
            SetForegroundColor(Color::DarkGrey),
            Print(format!("{:>3} P/M", ppm))
        )?;

        Ok(())
    }

    fn get_level_color(&self, level: u32) -> Color {
        match level {
            0..=4 => Color::Green,
            5..=9 => Color::Yellow,
            10..=14 => Color::Rgb { r: 255, g: 165, b: 0 },
            15..=19 => Color::Red,
            20..=24 => Color::Magenta,
            _ => Color::Rgb { r: 255, g: 100, b: 255 },
        }
    }

    fn render_controls(&mut self) -> io::Result<()> {
        let y = PLAYFIELD_Y_OFFSET + BOARD_VISIBLE_HEIGHT as u16 + 3;
        let x = PLAYFIELD_X_OFFSET;

        queue!(
            self.stdout,
            MoveTo(x, y),
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 120 }),
            Print("╭───────────────────────────────────────╮"),
            MoveTo(x, y + 1),
            Print("│"),
            SetForegroundColor(Color::Cyan),
            Print(" ←→"),
            SetForegroundColor(Color::DarkGrey),
            Print(" Move  "),
            SetForegroundColor(Color::Cyan),
            Print("↑"),
            SetForegroundColor(Color::DarkGrey),
            Print(" Rotate  "),
            SetForegroundColor(Color::Cyan),
            Print("Space"),
            SetForegroundColor(Color::DarkGrey),
            Print(" Drop  "),
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 120 }),
            Print("│"),
            MoveTo(x, y + 2),
            Print("│"),
            SetForegroundColor(Color::Cyan),
            Print(" Z"),
            SetForegroundColor(Color::DarkGrey),
            Print(" CCW   "),
            SetForegroundColor(Color::Cyan),
            Print("C"),
            SetForegroundColor(Color::DarkGrey),
            Print(" Hold    "),
            SetForegroundColor(Color::Cyan),
            Print("P"),
            SetForegroundColor(Color::DarkGrey),
            Print(" Pause     "),
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 120 }),
            Print("│"),
            MoveTo(x, y + 3),
            Print("╰───────────────────────────────────────╯"),
            ResetColor
        )?;

        Ok(())
    }

    fn draw_panel(&mut self, x: u16, y: u16, width: u16, height: u16, title: &str, title_color: Color) -> io::Result<()> {
        let border_color = Color::Rgb { r: 70, g: 70, b: 90 };

        queue!(
            self.stdout,
            SetForegroundColor(border_color),
            MoveTo(x, y),
            Print(simple_box::TOP_LEFT),
            SetForegroundColor(title_color),
            SetAttribute(Attribute::Bold),
            Print(format!(" {} ", title)),
            SetAttribute(Attribute::Reset),
            SetForegroundColor(border_color)
        )?;

        let title_len = title.len() as u16 + 2;
        for _ in title_len..width - 1 {
            queue!(self.stdout, Print(simple_box::HORIZONTAL))?;
        }
        queue!(self.stdout, Print(simple_box::TOP_RIGHT))?;

        for row in 1..height - 1 {
            queue!(self.stdout, MoveTo(x, y + row), Print(simple_box::VERTICAL))?;
            for _ in 1..width {
                queue!(self.stdout, Print(" "))?;
            }
            queue!(self.stdout, MoveTo(x + width, y + row), Print(simple_box::VERTICAL))?;
        }

        queue!(self.stdout, MoveTo(x, y + height - 1), Print(simple_box::BOTTOM_LEFT))?;
        for _ in 0..width - 1 {
            queue!(self.stdout, Print(simple_box::HORIZONTAL))?;
        }
        queue!(self.stdout, Print(simple_box::BOTTOM_RIGHT), ResetColor)?;

        Ok(())
    }

    fn render_mini_piece_bright(&mut self, x: u16, y: u16, piece_type: TetrominoType) -> io::Result<()> {
        let color = PIECE_COLORS_BRIGHT[piece_type.color_index()];
        self.render_piece_at(x, y, piece_type, color)
    }

    fn render_mini_piece(&mut self, x: u16, y: u16, piece_type: TetrominoType) -> io::Result<()> {
        let color = PIECE_COLORS[piece_type.color_index()];
        self.render_piece_at(x, y, piece_type, color)
    }

    fn render_mini_piece_dim(&mut self, x: u16, y: u16, piece_type: TetrominoType) -> io::Result<()> {
        self.render_piece_at(x, y, piece_type, (50, 50, 60))
    }

    fn render_piece_at(&mut self, x: u16, y: u16, piece_type: TetrominoType, color: (u8, u8, u8)) -> io::Result<()> {
        let shapes = piece_type.shapes();
        let offsets = shapes[0];

        queue!(self.stdout, SetForegroundColor(Color::Rgb { r: color.0, g: color.1, b: color.2 }))?;

        let min_x = offsets.iter().map(|(ox, _)| *ox).min().unwrap_or(0);
        let min_y = offsets.iter().map(|(_, oy)| *oy).min().unwrap_or(0);

        for &(ox, oy) in &offsets {
            let draw_x = x + ((ox - min_x) * CELL_WIDTH as i32) as u16;
            let draw_y = y + (-(oy - min_y)) as u16;
            queue!(self.stdout, MoveTo(draw_x, draw_y), Print(CELL_FILLED))?;
        }

        queue!(self.stdout, ResetColor)?;
        Ok(())
    }

    fn render_pause_overlay(&mut self) -> io::Result<()> {
        let x = PLAYFIELD_X_OFFSET + 2;
        let y = PLAYFIELD_Y_OFFSET + 7;

        for row in 0..7 {
            queue!(
                self.stdout,
                MoveTo(x, y + row),
                SetBackgroundColor(Color::Rgb { r: 20, g: 20, b: 40 }),
                Print("                      ")
            )?;
        }

        queue!(
            self.stdout,
            SetBackgroundColor(Color::Rgb { r: 20, g: 20, b: 40 }),
            MoveTo(x + 2, y + 1),
            SetForegroundColor(Color::Rgb { r: 255, g: 215, b: 0 }),
            SetAttribute(Attribute::Bold),
            Print("║║  PAUSED  ║║"),
            SetAttribute(Attribute::Reset),
            SetBackgroundColor(Color::Rgb { r: 20, g: 20, b: 40 }),
            MoveTo(x + 2, y + 3),
            SetForegroundColor(Color::Cyan),
            Print("[P]"),
            SetForegroundColor(Color::White),
            Print(" Resume"),
            MoveTo(x + 2, y + 4),
            SetForegroundColor(Color::Cyan),
            Print("[R]"),
            SetForegroundColor(Color::White),
            Print(" Restart"),
            MoveTo(x + 2, y + 5),
            SetForegroundColor(Color::Cyan),
            Print("[Q]"),
            SetForegroundColor(Color::White),
            Print(" Quit"),
            SetBackgroundColor(Color::Reset),
            ResetColor
        )?;

        Ok(())
    }

    fn render_game_over_overlay(&mut self, score: &ScoreManager) -> io::Result<()> {
        let x = PLAYFIELD_X_OFFSET + 1;
        let y = PLAYFIELD_Y_OFFSET + 5;

        for row in 0..12 {
            queue!(
                self.stdout,
                MoveTo(x, y + row),
                SetBackgroundColor(Color::Rgb { r: 40, g: 10, b: 10 }),
                Print("                        ")
            )?;
        }

        queue!(
            self.stdout,
            SetBackgroundColor(Color::Rgb { r: 40, g: 10, b: 10 }),
            MoveTo(x + 3, y + 1),
            SetForegroundColor(Color::Red),
            SetAttribute(Attribute::Bold),
            Print("╔═══════════════╗"),
            MoveTo(x + 3, y + 2),
            Print("║  GAME  OVER!  ║"),
            MoveTo(x + 3, y + 3),
            Print("╚═══════════════╝"),
            SetAttribute(Attribute::Reset),
            SetBackgroundColor(Color::Rgb { r: 40, g: 10, b: 10 }),
            MoveTo(x + 2, y + 5),
            SetForegroundColor(Color::Rgb { r: 255, g: 215, b: 0 }),
            Print(format!("  Score: {:>8}", score.score())),
            MoveTo(x + 2, y + 6),
            SetForegroundColor(Color::White),
            Print(format!("  Level: {:>8}", score.level())),
            MoveTo(x + 2, y + 7),
            Print(format!("  Lines: {:>8}", score.lines_cleared())),
            MoveTo(x + 2, y + 9),
            SetForegroundColor(Color::Cyan),
            Print(" [R]"),
            SetForegroundColor(Color::White),
            Print(" Restart"),
            MoveTo(x + 2, y + 10),
            SetForegroundColor(Color::Cyan),
            Print(" [Q]"),
            SetForegroundColor(Color::White),
            Print(" Quit"),
            SetBackgroundColor(Color::Reset),
            ResetColor
        )?;

        Ok(())
    }

    fn render_menu(&mut self) -> io::Result<()> {
        let center_x = PLAYFIELD_X_OFFSET + (self.playfield_char_width / 2) - 13;
        let y = PLAYFIELD_Y_OFFSET + 2;

        let colors = [
            Color::Rgb { r: 255, g: 100, b: 100 },
            Color::Rgb { r: 255, g: 200, b: 100 },
            Color::Rgb { r: 255, g: 255, b: 100 },
            Color::Rgb { r: 100, g: 255, b: 100 },
            Color::Rgb { r: 100, g: 200, b: 255 },
            Color::Rgb { r: 200, g: 100, b: 255 },
        ];

        for (i, line) in TITLE_ART.iter().enumerate() {
            queue!(
                self.stdout,
                MoveTo(center_x, y + i as u16),
                SetForegroundColor(colors[i % colors.len()]),
                Print(line)
            )?;
        }

        let pulse = (self.frame_counter / 15) % 2 == 0;
        let start_color = if pulse {
            Color::Rgb { r: 255, g: 255, b: 255 }
        } else {
            Color::Rgb { r: 200, g: 200, b: 200 }
        };

        queue!(
            self.stdout,
            MoveTo(center_x + 2, y + 9),
            SetForegroundColor(start_color),
            SetAttribute(Attribute::Bold),
            Print("▶ Press SPACE to Start"),
            SetAttribute(Attribute::Reset),
            MoveTo(center_x + 6, y + 11),
            SetForegroundColor(Color::DarkGrey),
            Print("[Q] Quit"),
            MoveTo(center_x + 2, y + 14),
            SetForegroundColor(Color::Rgb { r: 100, g: 100, b: 120 }),
            Print("────── Controls ──────"),
            MoveTo(center_x + 2, y + 15),
            SetForegroundColor(Color::Cyan),
            Print(" ←→ "),
            SetForegroundColor(Color::White),
            Print("Move    "),
            SetForegroundColor(Color::Cyan),
            Print("↑"),
            SetForegroundColor(Color::White),
            Print(" Rotate"),
            MoveTo(center_x + 2, y + 16),
            SetForegroundColor(Color::Cyan),
            Print(" Space "),
            SetForegroundColor(Color::White),
            Print("Hard Drop"),
            MoveTo(center_x + 2, y + 17),
            SetForegroundColor(Color::Cyan),
            Print(" C "),
            SetForegroundColor(Color::White),
            Print("Hold    "),
            SetForegroundColor(Color::Cyan),
            Print("P"),
            SetForegroundColor(Color::White),
            Print(" Pause"),
            ResetColor
        )?;

        Ok(())
    }

    pub fn render_size_error(&mut self) -> io::Result<()> {
        let (width, height) = terminal::size()?;

        queue!(
            self.stdout,
            Clear(ClearType::All),
            MoveTo(0, 0),
            SetForegroundColor(Color::Red),
            SetAttribute(Attribute::Bold),
            Print("⚠ Terminal Too Small!"),
            SetAttribute(Attribute::Reset),
            MoveTo(0, 2),
            SetForegroundColor(Color::White),
            Print(format!("Current size:  {}×{}", width, height)),
            MoveTo(0, 3),
            Print(format!("Required size: {}×{}", MIN_TERMINAL_WIDTH, MIN_TERMINAL_HEIGHT)),
            MoveTo(0, 5),
            SetForegroundColor(Color::Yellow),
            Print("Please resize your terminal window."),
            ResetColor
        )?;

        self.stdout.flush()?;
        Ok(())
    }

    pub fn cleanup(&mut self) -> io::Result<()> {
        terminal::disable_raw_mode()?;
        execute!(self.stdout, ResetColor, Clear(ClearType::All), Show, LeaveAlternateScreen)?;
        Ok(())
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}
