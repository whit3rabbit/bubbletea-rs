<h1 align="center">
  <img src="assets/readme_logo.png" alt="bubbletea-rs" width="660">
</h1>

<p align="center">
  <a href="https://github.com/whit3rabbit/bubbletea-rs/actions/workflows/ci.yml"><img src="https://github.com/whit3rabbit/bubbletea-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="https://crates.io/crates/bubbletea-rs"><img src="https://img.shields.io/crates/v/bubbletea-rs.svg" alt="Crates.io"></a>
  <a href="https://whit3rabbit.github.io/bubbletea-rs/"><img src="https://img.shields.io/badge/docs-GitHub%20Pages-7046db" alt="Documentation on GitHub Pages"></a>
</p>

## Table of contents

[Examples](#examples) · [The ecosystem](#the-ecosystem) · [Quick start](#quick-start) · [About](#about) · [Getting started](#getting-started) · [Development](#development) · [Documentation](#documentation) · [Ecosystem status](#ecosystem-status) · [Credits](#inspiration--credits) · [License](#license)

**bubbletea-rs** is a Rust framework for building terminal interfaces, inspired by [Bubble Tea](https://github.com/charmbracelet/bubbletea). Define your state, update it when messages arrive, and render it as text. Tokio runs asynchronous commands in the background.

> **[Read the documentation](https://whit3rabbit.github.io/bubbletea-rs/)**
>
> [Build your first app](https://whit3rabbit.github.io/bubbletea-rs/#guide), [browse 48 examples](https://whit3rabbit.github.io/bubbletea-rs/#examples), or [search the Rust API](https://whit3rabbit.github.io/bubbletea-rs/#api).

## Examples

Start with the [five-second countdown](https://whit3rabbit.github.io/bubbletea-rs/#example/simple) or try a [filterable list](https://whit3rabbit.github.io/bubbletea-rs/#example/list-default). Each example includes a terminal preview, a Cargo command, and the full Rust source. You can also [browse the example projects](examples/).

## The Ecosystem

The Rust Bubble Tea ecosystem consists of three complementary crates:

| Crate | Repository | Purpose |
|-------|------------|---------|
| **bubbletea-rs** | [bubbletea-rs](https://github.com/whit3rabbit/bubbletea-rs) | Core MVU framework with async runtime |
| **bubbletea-widgets** | [bubbles-rs](https://github.com/whit3rabbit/bubbles-rs) | Pre-built UI components (spinners, inputs, tables, etc.) |
| **lipgloss-extras** | [lipgloss-rs](https://github.com/whit3rabbit/lipgloss-rs) | Styling framework with colors, layouts, and rich text |

### Crates.io:

All crates are published to crates.io:

* https://crates.io/crates/bubbletea-rs
* https://crates.io/crates/bubbletea-widgets
* https://crates.io/crates/lipgloss
* > https://crates.io/crates/lipgloss-extras
* > https://crates.io/crates/lipgloss-list
* > https://crates.io/crates/lipgloss-table

### Quick Start

Add these dependencies to your `Cargo.toml`:

```toml
[dependencies]
bubbletea-rs = "0.2.0"
bubbletea-widgets = "0.3.0"
lipgloss-extras = { version = "0.1.3", features = ["full"] }
```

`bubbletea-rs` uses `default = []`. To enable file logging (`log_to_file`), add `features = ["logging"]`.

## About

Bubble Tea (Go) popularized a functional, message-passing architecture for building terminal applications. This project explores those ideas in Rust: an ergonomic, async-friendly take on the Model–Update–View pattern, with a focus on correctness, performance, and great developer experience.

### Core Features

- **Model-View-Update Architecture**: Clean separation of state, rendering, and updates
- **Async-First Design**: Built on Tokio with async commands and non-blocking operations  
- **Rich Styling**: Full color support, gradients, borders, and layouts via lipgloss-extras
- **Pre-built Components**: 13+ widgets including spinners, inputs, tables, progress bars
- **Progress Without Extra Crates**: `bubbletea_rs::progress` has a gradient bar, speed and time-left estimates, and byte/duration formatting
- **Command System**: Timers, HTTP requests, batch operations, and custom async commands
- **Terminal Controls**: Mouse support, alternate screen, window sizing, focus management
- **Type Safety**: Leverages Rust's type system for reliable, memory-safe TUIs

### Architecture

```
┌─────────────────┐    ┌──────────────────┐    ┌─────────────────┐
│   Model         │    │    Commands      │    │     View        │
│   (State)       │    │   (Async Ops)    │    │  (Rendering)    │
├─────────────────┤    ├──────────────────┤    ├─────────────────┤
│ • App state     │    │ • Timers         │    │ • lipgloss      │
│ • Business      │    │ • HTTP requests  │    │ • Styled text   │
│   logic         │    │ • File I/O       │    │ • Layouts       │
│ • Updates       │    │ • Custom async   │    │ • Components    │
└─────────────────┘    └──────────────────┘    └─────────────────┘
         │                       │                       │
         │                       ▼                       │
         │              ┌─────────────────┐              │
         └─────────────►│   bubbletea-rs  │◄─────────────┘
                        │   Event Loop    │
                        └─────────────────┘
```

## Getting Started

To run any example:

```bash
cd examples/simple  # or any example directory
cargo run
```

Or run directly from the workspace root:

```bash
cargo run -p simple-example
```

### Development

**Run tests:**
```bash
cargo test
```

**Format and lint:**
```bash
cargo fmt
cargo clippy
```

**Generate documentation:**
```bash
cargo doc --open
```

### Documentation

- **[Documentation site](https://whit3rabbit.github.io/bubbletea-rs/)** covers the examples and API on `main`, including unreleased changes.
- **[API Reference (docs.rs)](https://docs.rs/bubbletea-rs)** - Core bubbletea-rs APIs and patterns
- **[Widgets Guide (bubbletea-widgets)](https://github.com/whit3rabbit/bubbles-rs/blob/main/docs/API.md)** - Available components and usage
- **[Styling Guide (lipgloss-extras)](https://docs.rs/lipgloss-extras)** - Colors, layouts, and theming
- **[AGENTS.md](AGENTS.md)** - Development guidelines and patterns

## Ecosystem Status

| Component | Status | Version | Notes |
|-----------|--------|---------|-------|
| bubbletea-rs | ✅ Active | v0.2.0 | Core framework stable |
| bubbletea-widgets | ✅ Active | v0.3.0 | 13+ widgets available |
| lipgloss-extras | ✅ Active | v0.1.3 | Full styling support |

## Inspiration & Credits

- **[Bubble Tea (Go)](https://github.com/charmbracelet/bubbletea)** - The original and inspiration
- **[Charm](https://charm.sh)** - Beautiful CLI tools and design philosophy
- **[Elm Architecture](https://guide.elm-lang.org/architecture/)** - Model-View-Update pattern

This work draws heavily from Charmbracelet's design and spirit. If you're building in Go, you should absolutely use the original Bubble Tea. This Rust implementation aims to bring the same joy and productivity to the Rust ecosystem.

## License

MIT License - see [LICENSE](LICENSE) for details.

---

🫧 Built with bubbles, styled with charm, powered by Rust.
