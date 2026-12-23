# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Added
- `progress` module, standard library only: `bar()`, `Rate` (smoothed speed and time left), `format_bytes()` and `format_duration()`

### Changed
- Only the lines that changed since the last frame are written to the terminal. Frames with lines that may wrap, tabs, links or styles that span lines are still drawn whole, and so are all frames of a custom output writer. Programs that print to the terminal themselves while running need `clear_screen()` afterwards
- Models receive a `WindowSizeMsg` before the first frame, as in Go. Not sent with a custom output writer
- Frames are redrawn in place. Only the first one, and those after a clear, an alt screen switch or a resume, clear the whole screen
- Views taller than the terminal lose their top lines instead of scrolling, as in Go
- `gradient_filled_segment()` writes no color codes when `NO_COLOR` is set

### Fixed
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
