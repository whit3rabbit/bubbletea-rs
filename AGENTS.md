# AGENTS.md

This file provides guidance to coding agents when working with code in this repository.

## Build and Development Commands

- **Build:** `cargo build`
- **Check (faster):** `cargo check`
- **Run tests:** `cargo test`
- **Run single test:** `cargo test test_name`
- **Run tests in specific file:** `cargo test --test command_tests`
- **Run examples:** `cargo run -p simple-example` or `cd examples/simple && cargo run` (examples are workspace member crates, not `cargo run --example ...`)
- **Format code:** `cargo fmt`
- **Lint:** `cargo clippy`
- **Generate docs:** `cargo doc --open`

## Architecture Overview

This is a Rust implementation of the Bubble Tea TUI framework (originally Go), using the Model-View-Update (MVU) pattern.

### Core Components

1. **Model Trait** (`src/model.rs`): Defines the application state and behavior
   - `init()` - Initialize model and return optional startup command
   - `update(&mut self, msg: Msg)` - Process messages and update state
   - `view(&self) -> String` - Render the current state

2. **Program** (`src/program.rs`): The main runtime that:
   - Manages the event loop using tokio
   - Handles terminal I/O via crossterm
   - Processes messages through channels
   - Built using `ProgramBuilder` pattern

3. **Commands** (`src/command.rs`): Async futures that produce messages
   - `Cmd` type alias for `Pin<Box<dyn Future<Output = Option<Msg>>>>`
   - Factory functions like `quit()`, `tick()`, `batch()`, etc.

4. **Messages** (`src/event.rs`): All event types implementing message passing
   - `Msg` trait object for polymorphic messages
   - Concrete types: `KeyMsg`, `MouseMsg`, `WindowSizeMsg`, etc.

### Key Design Principles

- **1-to-1 Go API mapping**: Maintains compatibility with original Bubble Tea
- **Async-first**: Built on tokio runtime with async commands
- **Builder pattern**: `ProgramBuilder` for configuration
- **Type safety**: Leverages Rust's type system for safety

### Program Termination Patterns

The framework supports three types of program termination, mirroring Go's Bubble Tea:

1. **Graceful Exit (`quit()`)**: 
   - Use for normal user-initiated exit (q, esc keys)
   - Returns `Ok(model)` from `Program::run()`
   - Example: `return Some(quit());`

2. **Interrupt (`interrupt()`)**: 
   - Use for Ctrl+C or signal-based termination
   - Returns `Err(Error::Interrupted)` from `Program::run()`
   - Allows distinguishing interrupts from normal exits
   - Example: `return Some(interrupt());`

3. **Force Kill (`kill()`)**: 
   - Use for immediate termination
   - Returns `Err(Error::ProgramKilled)` from `Program::run()`
   - Example: `return Some(kill());`

**Error Handling Pattern:**
```rust
if let Err(err) = program.run().await {
    match err {
        bubbletea_rs::Error::Interrupted => {
            std::process::exit(130); // Unix convention for SIGINT
        }
        bubbletea_rs::Error::ProgramKilled => {
            std::process::exit(1);
        }
        _ => {
            eprintln!("Error: {}", err);
            std::process::exit(1);
        }
    }
}
```

### Testing Structure

- Unit tests in `src/` modules using `#[cfg(test)]`
- Integration tests in `tests/` directory
- Mock terminal support via `DummyTerminal`

### TUI Testing (`tui-testing-mcp`)

This repository configures the `tui-test` MCP server in `.mcp.json` using the `tui-testing-mcp` npm package (`npx -y tui-testing-mcp`) and defines all 48 examples as named targets in `tui-test.config.json`.

- **Use `buffer` mode** for full-screen or redraw-heavy TUIs, layout checks, cursor positioning, resize handling, and screen-state assertions (`wait_for_screen_stability`, `wait_for_screen_change`, `assert_contains`, `resize_session`, `close_session(captureArtifacts=true)`).
- **Use `stream` mode** for line-oriented CLIs and sequential transcript checks.
- **Named targets:** call `discover_targets()` to list all targets, `build_target(target="spinner")` to build one, and `launch_tui(target="spinner", mode="buffer")` to run it. Use `close_session(captureArtifacts=true)` to persist viewable `screen.html` and `screen.txt` artifacts.
- **Running the full 48-example PTY smoke test:**
  ```bash
  cargo build --workspace --bins
  cargo test --test examples_smoke -- --ignored --nocapture
  ```
  Writes per-example rendered 80×24 screens and formatting checks to `target/example-smoke-report.txt`.

### Important Notes

- Tokio is the only runtime (minimal features, no `tokio/full` or `tokio/macros`)
- `default = []`; logging to file is opt-in via the `logging` feature (`--features logging`)
- Public API exports are re-exported in `src/lib.rs` (including `prelude`) - maintain consistency when modifying

###  Avoid memory issues like:

#### Root cause

The spinner example used 
every()
 on init, on each tick, and again on space/style change. 
every()
 spawns a perpetual timer task that loops forever. Re-issuing it each tick accumulates many infinite tasks, which starves the event loop and makes keypresses lag or get dropped.

#### Fix applied

Switched the spinner to use 
tick()
 (single-shot timer) instead of 
every()
:
Updated imports to use 
tick
.
In 
init()
, schedule a single 
tick(interval, ...)
.
On 
SpinnerTickMsg
, advance the frame and schedule the next single 
tick
.
On space/style change, re-arm a single 
tick
 with the new interval.

---

## Timer Semantics Update: `tick()` first-fire delay

`tick()` uses `tokio::time::sleep(duration).await`, so it always waits one full `duration` before emitting its single message (and never panics on `Duration::ZERO`).

Implementation detail:
```rust
pub fn tick<F>(duration: Duration, f: F) -> Cmd
where
    F: FnOnce(Duration) -> Msg + Send + 'static,
{
    Box::pin(async move {
        tokio::time::sleep(duration).await;
        Some(f(duration))
    })
}
```

Guidance for examples:
- Use `tick()` for one-shot timers you re-arm in `update()`.
- Use `every()` only when you truly need a continuous repeating source and will not re-issue it frequently.

---

## Fixed: `batch()` Command Now Non-Blocking

**Issue**: The original `batch()` implementation was blocking - it used `futures::future::join_all()` which waited for ALL commands to complete. This caused animations to stutter because rapid animation frames were blocked by longer-running commands like 1-second timers.

**Fix Applied**: Converted `batch()` to a fire-and-forget operation that matches Go's `tea.Batch` behavior:
- Commands are now spawned immediately and concurrently
- `batch()` returns instantly without waiting
- Animation frames can process smoothly alongside timers

**Result**: Examples like `progress-animated` now work correctly with smooth 60fps animation while processing 1-second timer ticks concurrently.

**Code Impact**: Backward compatible - existing `batch()` usage continues to work without changes, but now performs correctly.

## Progress Bar: gradient colors and percent formatting

The static progress example (`examples/progress-static`) was updated to:
- Render a horizontal color gradient for the filled portion using `crossterm::style::Color::Rgb` and `Stylize`.
- Format the percentage as an integer (e.g., `100%` instead of `100.0%`).
- Clamp and schedule ticks so it increments in 25% steps until 100% and only re-arms the timer while `< 100%`.

Key snippet for gradient + formatting:
```rust
let percent = percent.clamp(0.0, 1.0);
let filled_width = (self.width as f64 * percent).round() as usize;
let empty_width = self.width.saturating_sub(filled_width);

// Gradient start/end (Go example colors)
let start = (0xFFu8, 0x7Cu8, 0xCBu8); // #FF7CCB
let end   = (0xFDu8, 0xFFu8, 0x8Cu8); // #FDFF8C

let mut filled_str = String::with_capacity(filled_width * 10);
for i in 0..filled_width {
    let t = if filled_width <= 1 { 1.0 } else { i as f64 / (filled_width - 1) as f64 };
    let r = (start.0 as f64 + (end.0 as f64 - start.0 as f64) * t).round() as u8;
    let g = (start.1 as f64 + (end.1 as f64 - start.1 as f64) * t).round() as u8;
    let b = (start.2 as f64 + (end.2 as f64 - start.2 as f64) * t).round() as u8;
    filled_str.push_str(&style('█').with(Color::Rgb { r, g, b }).to_string());
}
let empty_str = '░'.to_string().repeat(empty_width);
let bar = format!("{}{}", filled_str, empty_str);
let label = format!("{:>3.0}%", percent * 100.0);
format!("{} {}", bar, label)
```

Notes:
- The percent label uses `{:>3.0}%` to print an integer percentage without decimals.
- Rounding is applied to the filled width to better match visual expectation at midpoints.
- Width is adjusted on `WindowSizeMsg` to keep the bar responsive.

### Shared gradient rendering helper

When rendering progress bars (or any gradient text), use the shared helper in this crate to match Charm’s default gradient and avoid duplication:

- Module: `bubbletea_rs::gradient`
- API:
  - `gradient_filled_segment(width, ch) -> String`
  - `charm_default_gradient() -> ((u8,u8,u8),(u8,u8,u8))`
  - `lerp_rgb(start, end, t) -> (u8,u8,u8)`

Example usage in a `view()` implementation:

```rust
use bubbletea_rs::gradient::gradient_filled_segment;

let percent = percent.clamp(0.0, 1.0);
let filled_width = (bar_width as f64 * percent).round() as usize;
let empty_width = bar_width.saturating_sub(filled_width);

let filled = gradient_filled_segment(filled_width, '█');
let empty  = "░".repeat(empty_width);
let bar    = format!("{}{}", filled, empty);
```

Notes:
- This matches Charm’s default gradient (FF7CCB → FDFF8C) used in Bubble Tea examples.
- Prefer this helper over reimplementing color interpolation inline in each example.
- `examples/progress-static` and `examples/progress-animated` have been refactored to use this helper.

### Initial Render

`Program::run()` starts with `dirty = true`, so the first frame renders automatically on startup without needing a synthetic `InitRenderMsg` command. Older examples may still define `InitRenderMsg`, which is harmless but unnecessary for new code.

## Styling and Widgets

### Using lipgloss-extras

For styling TUI components, use `lipgloss-extras` instead of the old `lipgloss` crate:

**Dependencies:**
```toml
[dependencies]
bubbletea-widgets = "0.2.0"
bubbletea-rs = "0.1.0"
lipgloss-extras = { version = "0.1.2", features = ["full"] }
```

**Imports:**
```rust
use lipgloss_extras::lipgloss::{Color, Style};
#[cfg(feature = "lists")]
use lipgloss_extras::list::List;
#[cfg(feature = "tables")]
use lipgloss_extras::table::Table;
```

### Available Widgets (bubbletea-widgets)

Instead of writing UI components from scratch, use the pre-built widgets:

- **Spinner**: Loading indicators with multiple presets and styles
- **TextInput**: Single-line input with unicode, pasting, scrolling
- **TextArea**: Multi-line text input with soft-wrapping and vertical scrolling
- **Table**: Scrollable tables with headers, selection, and styling
- **Progress**: Progress bars with optional animation and gradients
- **Paginator**: Dot-style and numeric pagination
- **Viewport**: Vertically scrollable content areas
- **List**: Customizable lists with pagination and fuzzy filtering
- **FilePicker**: Directory navigation and file selection
- **Timer**: Countdown timers with start/stop/toggle
- **Stopwatch**: Count-up timers with start/stop/reset
- **Help**: Auto-generated help views from key bindings
- **Key**: Key binding management and help text generation

**Example Usage:**
```rust
use bubbletea_widgets::{spinner, textinput, progress};
use lipgloss_extras::lipgloss::{Style, Color};

// Spinner with custom style
let spinner = spinner::new(&[
    spinner::with_spinner(spinner::DOT.clone()),
    spinner::with_style(Style::new().foreground(Color::from("69")))
]);

// Text input with placeholder
let input = textinput::new()
    .placeholder("Enter text...")
    .width(30);

// Progress bar with gradient
let progress = progress::new(&[
    progress::with_width(40),
    progress::with_solid_fill('█')
]);
```

### Migration Notes

When migrating from custom implementations:
1. Replace hand-rolled spinners, inputs, tables, etc. with bubbletea-widgets
2. Use `lipgloss_extras::lipgloss::` for styling imports
3. Leverage built-in features like pagination, filtering, and key bindings
4. If original Go code used lipgloss, add comments about styles for future reference

### Docs

https://docs.rs/crate/bubbletea-widgets/latest
https://docs.rs/crate/lipgloss/latest
## Long-Running Memory & Profiling Gotchas

- **`MemoryMonitor` metrics**: Enable `.memory_monitoring(true)` and read via `ProgramHandle::memory_monitor()` / `memory_health()` (since `Program::run(self)` consumes `self`). `channel_depth` reflects live queued messages (`event_rx.len() + pending.len()`), and `peak_memory_bytes` samples process RSS via `getrusage(RUSAGE_SELF)` on Unix.
- **Saturating counters**: `MemoryMonitor::timer_removed()` and `task_completed()` saturate at `0` so an extra decrement never wraps to `u64::MAX`.
- **Nested task accounting**: Any spawned sub-tasks (such as `BatchCmdMsg` inside `deliver()` for `sequence`) must increment `task_spawned()` and decrement via an RAII `Drop` guard so aborts still balance the counter.
- **Subprocess cleanup**: `command::exec_process()` sets `kill_on_drop(true)` on `tokio::process::Command` so cancelled command tasks do not leave orphaned OS child processes.
- **High-water buffer shrinking**: `Terminal::render_buffer` and `Frame::content` shrink back toward 8 KB when idle capacity exceeds 64 KB (and `< 25%` is used), and `Program` shrinks oversized `pending` (`VecDeque`) and `active_timers` (`HashMap`) collections.
- **Legacy `EVENT_SENDER`**: Kept as a `OnceLock` for backwards compatibility; it retains the first `Program`'s sender for the process lifetime. Prefer `ProgramHandle` or `Program::sender()` in multi-program processes.

## Releasing

Full procedure: `docs/release.md`. Read it before bumping a version. The parts that go wrong:

- Order: publish `../lipgloss-rs` first if it changed, then `bubbletea-rs`, wait for the crates.io index, publish `bubbletea-widgets` (`../bubbles-rs`), wait, then move `examples/*/Cargo.toml` here to the new widgets version.
- Never bump `bubbletea-widgets` in `examples/*/Cargo.toml` before that version is on crates.io. `cargo publish` resolves the whole workspace and fails.
- A minor bump of `bubbletea-rs` needs a minor bump of `bubbletea-widgets`. A patch bump does not need a widgets release.
- Pushing a `v*` tag publishes to crates.io, which cannot be undone. Test both crates together first.
- Publish through the tag workflow only. Do not move a tag once its version is on crates.io.
- Every user-visible change goes under `[Unreleased]` in `CHANGELOG.md`.
