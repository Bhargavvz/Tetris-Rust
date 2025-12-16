# 🎮 Terminal Tetris

A pixel-perfect, arcade-authentic Tetris experience running entirely within a terminal, written in pure Rust with beautiful visuals and smooth gameplay.

![Tetris](https://img.shields.io/badge/Game-Tetris-cyan)
![Rust](https://img.shields.io/badge/Language-Rust-orange)
![Terminal](https://img.shields.io/badge/Platform-Terminal-green)

## ✨ Features

- 🎯 **Classic Tetris Gameplay** - All 7 tetromino pieces with authentic mechanics
- 🔄 **Super Rotation System (SRS)** - Full wall kick support for advanced play
- 👻 **Ghost Piece** - See exactly where your piece will land
- 📦 **Hold System** - Save a piece for later use
- 👀 **3-Piece Preview** - See the next 3 upcoming pieces
- 🏆 **Advanced Scoring** - Combos, Back-to-Back Tetris, and level bonuses
- 🎨 **Beautiful Visuals** - Colorful pieces, animated line clears, gradient borders
- ⚡ **Smooth Controls** - DAS (Delayed Auto-Shift) for responsive movement
- 📊 **Statistics** - Track score, level, lines, time, and pieces per minute
- 🖥️ **Cross-Platform** - Works on Windows, macOS, and Linux

## 🚀 Quick Start

```bash
# Clone and run
cargo run --release
```

## 🎮 Controls

| Action | Primary Key | Alternate |
|--------|-------------|-----------|
| Move Left | ← Arrow | A |
| Move Right | → Arrow | D |
| Soft Drop | ↓ Arrow | S |
| Hard Drop | Space | — |
| Rotate CW | ↑ Arrow | W / X |
| Rotate CCW | Z | — |
| Hold Piece | C | — |
| Pause | P | Esc |
| Quit | Q | — |
| Restart | R | (Game Over/Pause) |

## 📊 Scoring System

### Line Clears
| Lines | Name | Points |
|-------|------|--------|
| 1 | Single | 100 × level |
| 2 | Double | 300 × level |
| 3 | Triple | 500 × level |
| 4 | Tetris | 800 × level |

### Bonuses
- **Soft Drop**: 1 point per cell
- **Hard Drop**: 2 points per cell  
- **Back-to-Back Tetris**: 1.5× multiplier
- **Combo**: 50 × combo × level

## 🎯 Gameplay Features

### 7-Bag Randomizer
Pieces are dealt from shuffled bags of all 7 pieces, ensuring fair distribution. You'll never go more than 12 pieces without seeing a specific type.

### Lock Delay
When a piece lands, you have 500ms to reposition it. Lock delay resets up to 15 times when you move or rotate, giving you time for complex maneuvers.

### Level Progression
- Clear 10 lines to advance one level
- Speed increases following the official Tetris Guideline formula
- Maximum level: 29

## 🖥️ Requirements

- **Rust**: 1.70 or later
- **Terminal**: 50 columns × 26 rows minimum
- **Features**: ANSI colors, Unicode support

## 📁 Project Structure

```
tetris/
├── Cargo.toml          # Dependencies & config
├── README.md           # This file
└── src/
    ├── main.rs         # Entry point
    ├── game.rs         # Game loop & state machine
    ├── board.rs        # Playfield & collision
    ├── tetromino.rs    # Pieces & SRS rotation
    ├── input.rs        # Keyboard handling & DAS
    ├── render.rs       # Terminal graphics
    ├── scoring.rs      # Points & statistics
    └── constants.rs    # Configuration
```

## 🎨 Visual Features

- **Rainbow title screen** with animated "Press SPACE to Start"
- **Gradient borders** that fade from bright to dark
- **Animated line clears** with flashing effect
- **Color-coded levels** (green → yellow → orange → red → purple)
- **Clear type display** showing SINGLE, DOUBLE, TRIPLE, TETRIS, B2B TETRIS
- **Combo counter** for consecutive line clears
- **Subtle grid pattern** in empty spaces

## 📄 License

MIT License
