# Refresh the documentation

GitHub Pages serves the checked-in files in `docs/` directly. Open `docs/index.html` locally to preview the site. The browser needs JavaScript but no development server or npm packages.

Run these commands from the repository root on macOS with Rust, Cargo and Node 22 installed.

```sh
npm ci --prefix docs/tools
cargo build --workspace --bins
cargo doc --no-deps --all-features -p bubbletea-rs
node docs/tools/capture.mjs
node docs/tools/generate.mjs
```

The capture script starts the TUI testing MCP server and launches the example binaries in buffer mode. It uses the examples directory as HOME, supplies sample input to pipe and serves a temporary file over loopback for progress-download. The HTTP example contacts charm.sh.

To refresh a subset after the first capture, pass target names such as `node docs/tools/capture.mjs spinner table`. Check the output before generating. The generator replays the most recent transcript for each target under `artifacts/tui-test/doc-*/`, highlights each main.rs and extracts declarations and summaries from rustdoc.

Review changes to `docs/examples.js` and `docs/reference.js` before committing. Timings and randomized examples can change between captures. Edit the titles, categories and instructions in `docs/catalog.js`. Keep one entry per example in tui-test.config.json.
