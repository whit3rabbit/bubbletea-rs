# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

## [0.2.0] - 2026-12-24

### Added
- GitHub Pages documentation with 48 terminal previews, runnable examples, Rust source, and a searchable API reference
- `Program::with_model()`, `ProgramBuilder::with_model()`, and `ProgramBuilder::with_model_and_cmd()` to start a program with pre-constructed state without globals
- `ProgramHandle` (from `Program::handle()`) with `send()`, `send_msg()`, `quit()`, `kill()`, `is_finished()`, and `wait()`
- `Program::send_msg()` convenience method for typed messages
- `command::msg()`, `command::cmd()`, and `command::perform()` helpers
- `KeyMsg` convenience methods: `is_char()`, `is_ctrl()`, `is_alt()`, `is_enter()`, `is_esc()`, `has_ctrl()`, `has_alt()`, `has_shift()`
- Re-exported `KeyCode`, `KeyModifiers`, `MouseButton`, and `MouseEventKind` at the crate root and in `prelude` (plus `ProgramHandle`, `batch`, `cmd`, `msg`, `perform`, `quit`, `sequence`, `tick`)
- `TerminalInterface::print_line()` and `TerminalInterface::print_formatted()` (with default no-op implementations for backwards compatibility)

### Changed
- Dropped `tokio/full` and `tokio/macros` from normal dependencies; replaced all `tokio::select!` sites with zero-macro `poll_fn` combinators (removing `socket2` and `tokio-macros` from the dependency tree)
- Zero-allocation diff rendering in `Terminal::draw_changes()` and `\r\n` normalization for views
- Reused a single pinned `tokio::time::Sleep` in the event loop instead of re-registering timers per message
- Immediate commands use `std::future::ready` and fast-path via synchronous polling in `Program::run()` without spawning a Tokio task; empty `batch(vec![])` returns `None`
- `command::tick()` and `command::exec_process()` accept `FnOnce` closures
- Removed `async-trait`, `tokio-util`, `futures-core`, and `crossterm/event-stream` dependencies (eliminating `syn`, `quote`, `proc-macro2`, `unicode-ident`, and `futures-sink` from the dependency tree)
- Added crate-owned `bubbletea_rs::CancellationToken` replacing `tokio_util::sync::CancellationToken`
- `TerminalInterface` control methods are now synchronous; `render()`, `print_line()`, and `print_formatted()` return `TerminalFuture<'_>`
- `InputHandler` now reads terminal events via `crossterm::event::poll`/`read` on `tokio::task::spawn_blocking`
- `logging` is now an opt-in feature (`default = []`), and dead no-op features (`tokio-runtime`, `async-std-runtime`, `mouse-support`, `bracketed-paste`, `focus-reporting`, `testing`) were removed
- Removed dead `Batch` struct and crate-root `BatchMsgInternal` re-export; marked internal event structs `#[doc(hidden)]`
- Updated example manifests to `lipgloss-extras` `0.1.2`, dropped unused `crossterm/event-stream` features, and standardized `tokio` `1.55` and `crossterm` `0.29` version requirements

### Fixed
- The resizable table keeps its borders and footer visible on narrow terminals. Documentation previews preserve the terminal width of Japanese characters.
- `command::println()` and `command::printf()` now output via the terminal/custom writer and invalidate cached frames; `Program::println()` and `Program::printf()` honor `output_writer` and `without_renderer()`
- `log_to_file()` now installs a minimal std-only `FileLogger` and writes/flushes log records to disk
- `Program::kill()` and `Program::quit()` use out-of-band tokens so they cannot be dropped when the bounded event channel is full
- `ProgramBuilder::event_channel_buffer(Some(0)).build()` returns `Err(Error::Configuration(_))` instead of panicking
- `with_environment()` now updates an active `RwLock` so consecutive `Program`s in the same process can configure distinct environments
- Command panics now propagate when `catch_panics(false)` instead of being swallowed
- `Terminal::is_one_row()` / `open_styles()` now reject non-SGR, private, and malformed CSI sequences ending in `m`
- Custom `output_writer` mode in `Terminal` and `Drop` no longer mutates the process's real TTY or `stdout`
- `release_terminal()` disables raw mode last and runs all teardown steps even if one fails
- `apply_terminal_msg()` only updates tracked state when the terminal call succeeds
- `cleanup_tasks()` updates `MemoryMonitor` timer and task counts
- Removed duplicate `examples/autocomplete` and `examples/cellbuffer` workspace entries in `Cargo.toml`
- Wired `MemoryMonitor::set_channel_depth()` and periodic Unix `getrusage` RSS sampling for `peak_memory_bytes`, exposed `memory_monitor()` / `memory_health()` on `ProgramHandle`, made `timer_removed()` / `task_completed()` saturating at `0`, and tracked nested `deliver()` batch tasks via an RAII `Drop` guard
- Enabled `kill_on_drop(true)` on `command::exec_process()` so cancelled command tasks do not leak orphaned subprocesses
- Added high-water shrinking for `Terminal::render_buffer`, `Frame::content`, `Program`'s `pending` queue, and `active_timers` map

## [0.1.0] - 2026-12-23

### Added
- `progress` module, standard library only: `bar()`, `Rate` (smoothed speed and time left), `format_bytes()` and `format_duration()`
- `suspend()` restores the terminal, stops the process group and restores the modes on resume
- Mouse, focus, paste, cursor and window title commands take effect. They did nothing before

### Changed
- Requires tokio 1.55. `thiserror`, `anyhow`, `pin-project`, `parking_lot` and `async-std` are no longer dependencies, and the crate tree went from 53 to 32 crates
- `async-std-runtime` is a no-op feature. It never built without tokio
- `SIGTERM` quits the program and restores the terminal
- A panic in the model or a command returns `Error::ProgramPanic`
- Key release events are ignored on every platform
- `MouseMotion::Cell` and `enable_mouse_cell_motion()` report movement only while a button is held, as in Go. Use `All` for hovering. No change on Windows
- `sequence()` delivers each message once it is ready instead of all of them at the end, and waits for a `batch()` inside it to finish, as in Go
- Custom input arrives as it is read instead of line by line. `\r` counts as Enter, and invalid UTF-8 becomes `U+FFFD` instead of ending the program
- Only the lines that changed since the last frame are written to the terminal. Frames with lines that may wrap, tabs, links or styles that span lines are still drawn whole, and so are all frames of a custom output writer. Programs that print to the terminal themselves while running need `clear_screen()` afterwards
- Models receive a `WindowSizeMsg` before the first frame, as in Go. Not sent with a custom output writer
- Frames are redrawn in place. Only the first one, and those after a clear, an alt screen switch or a resume, clear the whole screen
- Views taller than the terminal lose their top lines instead of scrolling, as in Go
- `gradient_filled_segment()` writes no color codes when `NO_COLOR` is set

### Fixed
- Messages dropped when the queue was full, which could stop input or lose a quit
- Finished command tasks held in memory until exit
- `batch()`, `every()` and other runtime messages ignored inside `sequence()`
- `tick()` panicking with a zero duration
- A custom output writer that is stuck making the program ignore its cancellation token, Ctrl+C and SIGTERM
- `spinners` example: every change of spinner adding a timer that never stopped
- Every frame being added to the scrollback in terminals that save the screen when it is cleared
- `progress-animated` and `progress-download` examples: percentage wrapping onto a second line
- `progress-download` example: panic on startup, bar lagging behind fast downloads and stopping short of 100%, and downloads that failed midway leaving the program waiting
- `progress-download` and `package-manager` examples: overlapping animation timers

## [0.0.9] - 2025-01-22

### Fixed
- Eliminate double key events on Windows (#10)

### Changed
- Minor formatting fixes in `src/program.rs` for CI compliance

## [0.0.8] - 2025-01-XX

### Added
- Handle `RequestWindowSizeMsg` in Program
- Responsive layout and window size handling to paginator example
- Examples for paginator, window sizing, and table components
- Split-editors example

### Fixed
- Batch command tests for non-blocking behavior
- Various formatting and CI fixes

### Changed
- Dependency updates via Dependabot

## [0.0.7] and earlier

See [GitHub releases](https://github.com/whit3rabbit/bubbletea-rs/releases) for earlier versions.
