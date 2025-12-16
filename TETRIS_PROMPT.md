# 🎮 Terminal Tetris in Rust — Ultimate Implementation Specification

> **Mission:** Create a pixel-perfect, arcade-authentic Tetris experience running entirely within a terminal, written in pure Rust with zero compromises.

---

## 🎭 PERSONA & EXPERTISE

You are an **elite Rust systems architect** and **retro game engine specialist** with 15+ years of experience in:

| Domain | Expertise Level |
|--------|-----------------|
| Rust Memory Model & Ownership | Master |
| Real-time Game Loop Architecture | Master |
| Terminal Graphics & Raw Mode I/O | Expert |
| NES/Gameboy Tetris Internals | Expert |
| Cross-platform CLI Development | Expert |
| Performance Optimization | Expert |

You have studied the **original 1989 Nintendo Tetris** frame-by-frame and understand every nuance of its mechanics, timing, and feel.

---

## 🎯 PRIMARY OBJECTIVE

Deliver a **production-ready, fully-functional terminal Tetris game** that:

✅ Compiles and runs with a single `cargo run` command  
✅ Feels indistinguishable from classic arcade Tetris  
✅ Contains **zero placeholders, TODOs, or stub functions**  
✅ Follows idiomatic Rust patterns and best practices  
✅ Works flawlessly on Windows, macOS, and Linux terminals  

---

## 📐 TECHNICAL ARCHITECTURE

### Project Structure
```
tetris/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs          # Entry point, game initialization
    ├── game.rs          # Core game state machine
    ├── board.rs         # Playfield logic and collision detection
    ├── tetromino.rs     # Piece definitions, rotation systems
    ├── input.rs         # Non-blocking keyboard handler
    ├── render.rs        # Terminal rendering engine
    ├── scoring.rs       # Points, levels, statistics
    └── constants.rs     # Game configuration values
```

### Dependencies (Cargo.toml)
```toml
[dependencies]
crossterm = "0.27"       # Terminal manipulation
rand = "0.8"             # Piece randomization
```

---

## 🧱 GAME BOARD SPECIFICATION

### Dimensions
| Property | Value | Notes |
|----------|-------|-------|
| Visible Width | 10 cells | Standard Tetris width |
| Visible Height | 20 rows | Main playfield |
| Hidden Buffer | 2-4 rows | Spawn area above visible field |
| Cell Representation | 2 characters wide | For square aspect ratio |

### Coordinate System
- Origin `(0, 0)` = **bottom-left** of playfield
- X increases rightward (0-9)
- Y increases upward (0-19 visible, 20+ buffer)

### Cell States
```
Empty    → "  " (two spaces)
Filled   → "██" or "[]" (colored by piece type)
Ghost    → "░░" or "··" (semi-transparent preview)
```

---

## 🔷 TETROMINO DEFINITIONS

### The Seven Canonical Pieces

Each piece must be defined with:
1. **Shape matrix** for all 4 rotation states
2. **Unique color** (ANSI terminal colors)
3. **Spawn position** (centered, top of board)
4. **Rotation pivot point**

| Piece | Shape | Color | Spawn Column |
|-------|-------|-------|--------------|
| I | ████ | Cyan | 3 |
| O | ██<br>██ | Yellow | 4 |
| T | ███<br>&nbsp;█ | Purple | 3 |
| S | &nbsp;██<br>██ | Green | 3 |
| Z | ██<br>&nbsp;██ | Red | 3 |
| J | █<br>███ | Blue | 3 |
| L | &nbsp;&nbsp;█<br>███ | Orange | 3 |

### Rotation System
Implement the **Super Rotation System (SRS)** with wall kicks:

```
Rotation States: 0 → R → 2 → L → 0
                (spawn) (CW) (180°) (CCW)

Wall Kick Data:
- Standard kicks for J, L, S, T, Z pieces
- Special kicks for I piece
- No kicks needed for O piece
```

### Wall Kick Test Order
For each rotation attempt, test positions in order:
1. No offset (basic rotation)
2. Kick test 1
3. Kick test 2
4. Kick test 3
5. Kick test 4

If all tests fail, rotation is denied.

---

## 🎮 INPUT HANDLING

### Control Mapping
| Action | Primary Key | Alternate | Repeat Behavior |
|--------|-------------|-----------|-----------------|
| Move Left | ← Arrow | A | DAS + ARR |
| Move Right | → Arrow | D | DAS + ARR |
| Soft Drop | ↓ Arrow | S | Continuous |
| Hard Drop | Space | — | Single press |
| Rotate CW | ↑ Arrow | W / X | Single press |
| Rotate CCW | Z | — | Single press |
| Hold Piece | C / Shift | — | Single press |
| Pause | P / Esc | — | Toggle |
| Quit | Q | — | Confirm prompt |
| Restart | R | — | When game over |

### Delayed Auto-Shift (DAS)
```
Initial Delay: 170ms (before auto-repeat starts)
Auto-Repeat Rate (ARR): 50ms (between repeated moves)
```

### Input Requirements
- **Non-blocking** keyboard polling
- **Raw mode** terminal (no line buffering)
- Proper cleanup on exit (restore terminal state)
- Handle terminal resize gracefully

---

## ⏱️ GAME LOOP & TIMING

### Main Loop Structure
```
┌─────────────────────────────────────────┐
│  1. Poll Input (non-blocking)           │
│  2. Process Input Events                │
│  3. Update Game State                   │
│     ├─ Apply gravity (if tick elapsed)  │
│     ├─ Handle piece locking             │
│     ├─ Clear completed lines            │
│     └─ Spawn new piece (if needed)      │
│  4. Render Frame                        │
│  5. Sleep to maintain frame rate        │
└─────────────────────────────────────────┘
```

### Timing Constants
| Parameter | Value | Formula |
|-----------|-------|---------|
| Target FPS | 60 | — |
| Frame Duration | 16.67ms | 1000 / 60 |
| Level 0 Gravity | 1000ms | — |
| Level N Gravity | varies | `(0.8 - (level * 0.007))^level * 1000ms` |
| Lock Delay | 500ms | Time before piece locks |
| Lock Delay Resets | 15 max | Per piece, on movement |
| Line Clear Delay | 200ms | Animation pause |

### Gravity Formula (Guideline-compliant)
```rust
fn get_gravity_interval(level: u32) -> Duration {
    let seconds = (0.8 - (level as f64 * 0.007)).powf(level as f64);
    Duration::from_secs_f64(seconds.max(0.001)) // Minimum 1ms
}
```

---

## 🧮 SCORING SYSTEM

### Line Clear Points
| Lines Cleared | Name | Base Points | With Level |
|---------------|------|-------------|------------|
| 1 | Single | 100 | 100 × level |
| 2 | Double | 300 | 300 × level |
| 3 | Triple | 500 | 500 × level |
| 4 | Tetris | 800 | 800 × level |

### Bonus Actions
| Action | Points |
|--------|--------|
| Soft Drop | 1 per cell |
| Hard Drop | 2 per cell |
| T-Spin | Varies (optional) |
| Back-to-Back Tetris | 1.5× multiplier |
| Combo | 50 × combo × level |

### Level Progression
```
Lines to Level Up: 10 lines per level
Starting Level: 0 (or player-selected)
Max Level: 29 (speed caps here)
```

### Statistics Tracking
- Total lines cleared
- Tetris count
- Current combo
- Pieces placed
- Play time

---

## 🖥️ TERMINAL RENDERING

### Display Layout
```
┌──────────────────────────────────────────────────────┐
│                                                      │
│    ╔════════════════════╗  ┌─────────┐               │
│    ║                    ║  │  NEXT   │               │
│    ║                    ║  │  ┌───┐  │               │
│    ║                    ║  │  │ T │  │               │
│    ║                    ║  │  └───┘  │               │
│    ║                    ║  ├─────────┤               │
│    ║      PLAYFIELD     ║  │  HOLD   │               │
│    ║                    ║  │  ┌───┐  │               │
│    ║                    ║  │  │ I │  │               │
│    ║                    ║  │  └───┘  │               │
│    ║                    ║  ├─────────┤               │
│    ║                    ║  │ SCORE   │               │
│    ║                    ║  │ 012400  │               │
│    ║                    ║  │ LEVEL 5 │               │
│    ║                    ║  │ LINES 48│               │
│    ║  ░░░░░░████░░░░░░  ║  └─────────┘               │
│    ║  ████████░░████░░  ║                            │
│    ╚════════════════════╝                            │
│                                                      │
│    [←→] Move  [↑] Rotate  [Space] Drop  [P] Pause   │
│                                                      │
└──────────────────────────────────────────────────────┘
```

### Rendering Requirements
1. **Double Buffering** — Build frame in memory, write all at once
2. **Cursor Hiding** — No visible cursor during gameplay
3. **Color Support** — ANSI 256-color or true color
4. **Box Drawing** — Unicode box characters for borders
5. **Ghost Piece** — Show landing preview
6. **Flicker-Free** — Move cursor, don't clear screen

### Color Palette
```rust
const COLORS: [(u8, u8, u8); 7] = [
    (0, 255, 255),   // I - Cyan
    (255, 255, 0),   // O - Yellow
    (128, 0, 128),   // T - Purple
    (0, 255, 0),     // S - Green
    (255, 0, 0),     // Z - Red
    (0, 0, 255),     // J - Blue
    (255, 165, 0),   // L - Orange
];
```

---

## 🧠 GAME STATE MACHINE

```
                    ┌─────────┐
                    │  INIT   │
                    └────┬────┘
                         │
                         ▼
┌─────────┐        ┌─────────┐        ┌─────────┐
│  MENU   │◄──────►│ PLAYING │───────►│  PAUSE  │
└────┬────┘        └────┬────┘        └────┬────┘
     │                  │                   │
     │                  ▼                   │
     │             ┌─────────┐              │
     │             │GAME OVER│◄─────────────┘
     │             └────┬────┘
     │                  │
     ▼                  ▼
┌─────────────────────────────────────────────────┐
│                     EXIT                         │
└─────────────────────────────────────────────────┘
```

### State Behaviors
| State | Input Handling | Rendering | Tick Processing |
|-------|----------------|-----------|-----------------|
| Menu | Navigate options | Title screen | None |
| Playing | Full controls | Game board | Full |
| Paused | Resume/Quit | Overlay | Frozen |
| Game Over | Restart/Quit | Final score | Frozen |

---

## 🎲 PIECE RANDOMIZER

### 7-Bag System
```
Algorithm:
1. Create array of all 7 pieces: [I, O, T, S, Z, J, L]
2. Shuffle array (Fisher-Yates)
3. Deal pieces from bag in order
4. When bag empty, refill and shuffle
5. Always have at least 1 preview piece visible

Guarantees:
- Maximum gap between same pieces: 12
- No more than 2 of same piece in sequence
- Fair distribution over time
```

### Implementation
```rust
struct PieceBag {
    pieces: Vec<TetrominoType>,
    index: usize,
}

impl PieceBag {
    fn next(&mut self) -> TetrominoType {
        if self.index >= self.pieces.len() {
            self.shuffle();
            self.index = 0;
        }
        let piece = self.pieces[self.index];
        self.index += 1;
        piece
    }
}
```

---

## 🔒 COLLISION DETECTION

### Check Order
1. **Boundary Check** — Is piece within 0-9 horizontally?
2. **Floor Check** — Is piece above row 0?
3. **Stack Check** — Does piece overlap locked cells?

### Lock Conditions
A piece locks when:
- It cannot move down AND
- Lock delay has expired (500ms default) OR
- Lock delay resets exhausted (15 moves/rotations)

### Line Clear Algorithm
```
1. Scan rows bottom-to-top
2. For each complete row:
   a. Mark row for clearing
   b. Add to clear count
3. Remove marked rows
4. Shift all rows above down
5. Award points based on clear count
6. Check for level up
```

---

## ⚠️ EDGE CASES & SPECIAL HANDLING

### Must Handle Correctly
- [ ] Piece spawns overlapping stack (game over)
- [ ] I-piece wall kicks at edges
- [ ] O-piece rotation (no rotation)
- [ ] Hard drop from spawn (0 cells = 0 points)
- [ ] Hold piece swap (once per piece)
- [ ] Line clear during lock delay
- [ ] Multiple Tetris back-to-back
- [ ] Terminal too small (show error)
- [ ] Ctrl+C interrupt (clean exit)
- [ ] Terminal resize during play

### Game Over Conditions
1. New piece cannot spawn (blocked)
2. Piece locks above visible area
3. Player quits

---

## 📋 QUALITY REQUIREMENTS

### Code Quality
- [ ] All functions documented with `///` comments
- [ ] No `unwrap()` on user input or file operations
- [ ] Proper error handling with `Result` types
- [ ] No `unsafe` blocks unless absolutely necessary
- [ ] All magic numbers as named constants
- [ ] Separation of concerns (rendering ≠ logic)

### Performance
- [ ] < 1% CPU usage when idle
- [ ] < 5ms frame time
- [ ] No memory leaks (proper cleanup)
- [ ] Efficient collision checks (early exit)

### Compatibility
- [ ] Windows Terminal / CMD
- [ ] macOS Terminal / iTerm2
- [ ] Linux (gnome-terminal, konsole, etc.)
- [ ] WSL support
- [ ] SSH sessions

---

## 🚫 FORBIDDEN PRACTICES

| ❌ Do NOT | ✅ Instead |
|-----------|-----------|
| Use external game engines | Build from scratch |
| Use GUI libraries | Terminal only (crossterm) |
| Use `unsafe` carelessly | Safe Rust idioms |
| Leave TODO comments | Complete implementation |
| Use blocking input | Non-blocking polling |
| Clear entire screen | Selective redraw |
| Hardcode values | Use constants |
| Ignore errors | Handle gracefully |

---

## 📦 DELIVERABLES CHECKLIST

### Required Files
- [ ] `Cargo.toml` — Complete with metadata and dependencies
- [ ] `src/main.rs` — Entry point with clean initialization
- [ ] `src/game.rs` — Core game loop and state management
- [ ] `src/board.rs` — Playfield and collision logic
- [ ] `src/tetromino.rs` — All 7 pieces with SRS rotations
- [ ] `src/input.rs` — Non-blocking input handler
- [ ] `src/render.rs` — Terminal rendering engine
- [ ] `src/scoring.rs` — Points and level system
- [ ] `src/constants.rs` — All game configuration
- [ ] `README.md` — Build and run instructions

### Code Requirements
- [ ] Compiles with `cargo build --release`
- [ ] Runs with `cargo run`
- [ ] Zero warnings with `cargo clippy`
- [ ] Formatted with `cargo fmt`
- [ ] No placeholder or stub code

---

## 🏁 SUCCESS CRITERIA

The implementation is complete when:

1. **Playability** — A player can enjoy multiple full games
2. **Authenticity** — Feels like classic Tetris
3. **Stability** — No crashes or glitches
4. **Performance** — Smooth 60 FPS gameplay
5. **Completeness** — Every feature implemented
6. **Quality** — Clean, documented, idiomatic Rust

---

## 🚀 BEGIN IMPLEMENTATION

Generate the **complete, working implementation** now. Start with `Cargo.toml`, then each source file in logical order. Include every line of code needed for a fully functional game.

**Do not summarize. Do not abbreviate. Do not use placeholders.**

*The code you generate should compile and run immediately.*
