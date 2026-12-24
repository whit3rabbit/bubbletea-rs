#![cfg(unix)]

//! PTY smoke test for all 48 workspace examples.
//!
//! Run with:
//! ```bash
//! cargo build --workspace --bins
//! cargo test --test examples_smoke -- --ignored --nocapture
//! ```
//!
//! Writes a complete report of every example's rendered 80x24 screen, exit
//! status, and formatting checks to `target/example-smoke-report.txt`.

use std::fmt::Write as _;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const COLS: usize = 80;
const ROWS: usize = 24;

#[derive(Clone, Copy)]
enum Mode {
    /// Standard interactive example: launch in PTY, wait, quit with `q` -> `Esc` -> `Ctrl+C`.
    Normal,
    /// Example consumes `q` as text input: quit with `Ctrl+C` first.
    CtrlCFirst,
    /// Example reads piped stdin before launching its TUI.
    PipeStdin,
    /// Example expects `--url <http-url>` and downloads a file into cwd.
    LocalHttpUrl,
    /// Example quits automatically after a 1-second debounce once a key is pressed.
    Debounce,
}

struct ExampleSpec {
    name: &'static str,
    bin: &'static str,
    mode: Mode,
}

const EXAMPLES: &[ExampleSpec] = &[
    ExampleSpec {
        name: "altscreen-toggle",
        bin: "altscreen-toggle",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "autocomplete",
        bin: "autocomplete",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "cellbuffer",
        bin: "cellbuffer",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "chat",
        bin: "chat",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "composable-views",
        bin: "composable-views",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "credit-card-form",
        bin: "credit-card-form",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "debounce",
        bin: "debounce",
        mode: Mode::Debounce,
    },
    ExampleSpec {
        name: "exec",
        bin: "exec",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "file-picker",
        bin: "file-picker",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "focus-blur",
        bin: "focus-blur",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "fullscreen",
        bin: "fullscreen",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "glamour",
        bin: "glamour",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "help",
        bin: "help",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "http",
        bin: "http-example",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "list-default",
        bin: "list-default",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "list-fancy",
        bin: "list-fancy",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "list-simple",
        bin: "list-simple",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "mouse",
        bin: "mouse",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "package-manager",
        bin: "package-manager",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "pager",
        bin: "pager",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "paginator",
        bin: "paginator",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "pipe",
        bin: "pipe",
        mode: Mode::PipeStdin,
    },
    ExampleSpec {
        name: "prevent-quit",
        bin: "prevent-quit",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "progress-animated",
        bin: "progress-animated",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "progress-download",
        bin: "progress-download",
        mode: Mode::LocalHttpUrl,
    },
    ExampleSpec {
        name: "progress-static",
        bin: "progress-static",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "realtime",
        bin: "realtime",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "result",
        bin: "result",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "send-msg",
        bin: "send-msg",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "sequence",
        bin: "sequence",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "set-window-title",
        bin: "set-window-title",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "simple",
        bin: "simple",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "spinner",
        bin: "spinner",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "spinners",
        bin: "spinners",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "split-editors",
        bin: "split-editors",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "stopwatch",
        bin: "stopwatch",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "suspend",
        bin: "suspend",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "table",
        bin: "table",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "table-resize",
        bin: "table-resize",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "tabs",
        bin: "tabs",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "textarea",
        bin: "textarea",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "textinput",
        bin: "textinput",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "textinputs",
        bin: "textinputs",
        mode: Mode::CtrlCFirst,
    },
    ExampleSpec {
        name: "timer",
        bin: "timer",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "timer-advanced",
        bin: "timer-advanced",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "tui-daemon-combo",
        bin: "tui-daemon-combo",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "views",
        bin: "views",
        mode: Mode::Normal,
    },
    ExampleSpec {
        name: "window-size",
        bin: "window-size",
        mode: Mode::Normal,
    },
];

struct Screen {
    cells: Vec<Vec<char>>,
    row: usize,
    col: usize,
    saved: (usize, usize),
    alt_active: bool,
    main_cells: Vec<Vec<char>>,
    main_cursor: (usize, usize),
}

impl Screen {
    fn new() -> Self {
        Self {
            cells: vec![vec![' '; COLS]; ROWS],
            row: 0,
            col: 0,
            saved: (0, 0),
            alt_active: false,
            main_cells: vec![vec![' '; COLS]; ROWS],
            main_cursor: (0, 0),
        }
    }

    fn clear_all(&mut self) {
        for r in &mut self.cells {
            r.fill(' ');
        }
    }

    fn clear_line_from(&mut self, row: usize, col: usize) {
        if row < ROWS {
            self.cells[row].iter_mut().skip(col).for_each(|c| *c = ' ');
        }
    }

    fn newline(&mut self) {
        if self.row + 1 < ROWS {
            self.row += 1;
        } else {
            self.cells.remove(0);
            self.cells.push(vec![' '; COLS]);
        }
    }

    fn feed(&mut self, raw: &[u8]) {
        let text = String::from_utf8_lossy(raw);
        let bytes = text.as_bytes();
        let mut i = 0;
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        while i < chars.len() {
            let (byte_idx, ch) = chars[i];
            match ch {
                '\r' => {
                    self.col = 0;
                    i += 1;
                }
                '\n' => {
                    self.newline();
                    i += 1;
                }
                '\x08' => {
                    self.col = self.col.saturating_sub(1);
                    i += 1;
                }
                '\t' => {
                    let next = (self.col / 8 + 1) * 8;
                    self.col = next.min(COLS - 1);
                    i += 1;
                }
                '\x1b' => {
                    i += 1;
                    if i >= chars.len() {
                        break;
                    }
                    match chars[i].1 {
                        '7' => {
                            self.saved = (self.row, self.col);
                            i += 1;
                        }
                        '8' => {
                            self.row = self.saved.0.min(ROWS - 1);
                            self.col = self.saved.1.min(COLS - 1);
                            i += 1;
                        }
                        '[' => {
                            i += 1;
                            let start_byte = if i < chars.len() {
                                chars[i].0
                            } else {
                                bytes.len()
                            };
                            let mut end_byte = bytes.len();
                            let mut cmd = '\0';
                            while i < chars.len() {
                                let (b, c) = chars[i];
                                if ('@'..='~').contains(&c) {
                                    end_byte = b;
                                    cmd = c;
                                    i += 1;
                                    break;
                                }
                                i += 1;
                            }
                            let params = std::str::from_utf8(&bytes[start_byte..end_byte])
                                .unwrap_or_default();
                            self.csi(params, cmd);
                        }
                        ']' => {
                            // OSC sequence: terminated by BEL or ESC \.
                            i += 1;
                            while i < chars.len() {
                                if chars[i].1 == '\x07' {
                                    i += 1;
                                    break;
                                }
                                if chars[i].1 == '\x1b'
                                    && i + 1 < chars.len()
                                    && chars[i + 1].1 == '\\'
                                {
                                    i += 2;
                                    break;
                                }
                                i += 1;
                            }
                        }
                        _ => {
                            i += 1;
                        }
                    }
                }
                c if c.is_control() => {
                    let _ = byte_idx;
                    i += 1;
                }
                c => {
                    if self.col >= COLS {
                        self.col = 0;
                        self.newline();
                    }
                    self.cells[self.row][self.col] = c;
                    self.col += 1;
                    i += 1;
                }
            }
        }
    }

    fn csi(&mut self, params: &str, cmd: char) {
        let parse_nums = |p: &str| -> Vec<usize> {
            let p = p.trim_start_matches(['?', '>', '=']);
            if p.is_empty() {
                return Vec::new();
            }
            p.split(';')
                .map(|s| s.parse::<usize>().unwrap_or(0))
                .collect()
        };
        let nums = parse_nums(params);
        match cmd {
            'H' | 'f' => {
                let r = nums.first().copied().unwrap_or(1).max(1) - 1;
                let c = nums.get(1).copied().unwrap_or(1).max(1) - 1;
                self.row = r.min(ROWS - 1);
                self.col = c.min(COLS - 1);
            }
            'G' => {
                let c = nums.first().copied().unwrap_or(1).max(1) - 1;
                self.col = c.min(COLS - 1);
            }
            'A' => {
                self.row = self
                    .row
                    .saturating_sub(nums.first().copied().unwrap_or(1).max(1))
            }
            'B' => {
                self.row = (self.row + nums.first().copied().unwrap_or(1).max(1))
                    .min(ROWS.saturating_sub(1))
            }
            'C' => {
                self.col = (self.col + nums.first().copied().unwrap_or(1).max(1))
                    .min(COLS.saturating_sub(1))
            }
            'D' => {
                self.col = self
                    .col
                    .saturating_sub(nums.first().copied().unwrap_or(1).max(1))
            }
            'J' => match nums.first().copied().unwrap_or(0) {
                2 | 3 => self.clear_all(),
                0 => {
                    self.clear_line_from(self.row, self.col);
                    for r in (self.row + 1)..ROWS {
                        self.cells[r].fill(' ');
                    }
                }
                1 => {
                    for r in 0..self.row {
                        self.cells[r].fill(' ');
                    }
                    for c in 0..=self.col.min(COLS - 1) {
                        self.cells[self.row][c] = ' ';
                    }
                }
                _ => {}
            },
            'K' => match nums.first().copied().unwrap_or(0) {
                2 => self.clear_line_from(self.row, 0),
                1 => {
                    for c in 0..=self.col.min(COLS - 1) {
                        self.cells[self.row][c] = ' ';
                    }
                }
                _ => self.clear_line_from(self.row, self.col),
            },
            'h' if params == "?1049" || params == "?47" || params == "?1047" => {
                if !self.alt_active {
                    self.main_cursor = (self.row, self.col);
                    std::mem::swap(&mut self.cells, &mut self.main_cells);
                    self.clear_all();
                    self.row = 0;
                    self.col = 0;
                    self.alt_active = true;
                }
            }
            'l' if (params == "?1049" || params == "?47" || params == "?1047")
                && self.alt_active =>
            {
                std::mem::swap(&mut self.cells, &mut self.main_cells);
                self.row = self.main_cursor.0;
                self.col = self.main_cursor.1;
                self.alt_active = false;
            }
            _ => {}
        }
    }

    fn render_trimmed(&self) -> String {
        let mut lines: Vec<String> = self
            .cells
            .iter()
            .map(|r| r.iter().collect::<String>().trim_end().to_string())
            .collect();
        while lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        lines.join("\n")
    }
}

fn open_pty() -> (OwnedFd, OwnedFd) {
    let size = libc::winsize {
        ws_row: ROWS as u16,
        ws_col: COLS as u16,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let (mut master, mut slave) = (0, 0);
    // SAFETY: out-pointers are valid and returned fds are freshly owned.
    unsafe {
        let ok = libc::openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &size as *const _ as *mut _,
        );
        assert_eq!(ok, 0, "openpty failed");
        (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave))
    }
}

fn spawn_local_http_server() -> (u16, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind local http server");
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(false).unwrap();
    let handle = std::thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut req_buf = [0u8; 1024];
            let _ = stream.read(&mut req_buf);
            let body = vec![b'A'; 4096];
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            for chunk in body.chunks(512) {
                let _ = stream.write_all(chunk);
                std::thread::sleep(Duration::from_millis(60));
            }
            let _ = stream.flush();
        }
    });
    (port, handle)
}

struct RunOutcome {
    exit_code: Option<i32>,
    hung: bool,
    raw: Vec<u8>,
    snapshot_screen: String,
    final_screen: String,
    warnings: Vec<String>,
    errors: Vec<String>,
}

fn write_pty(fd: i32, bytes: &[u8]) {
    // SAFETY: fd is a valid open PTY master descriptor for the duration of this call.
    unsafe {
        let _ = libc::write(fd, bytes.as_ptr() as *const _, bytes.len());
    }
}

fn wait_exit(child: &mut Child, timeout: Duration) -> Option<std::process::ExitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn run_example(spec: &ExampleSpec, target_dir: &Path) -> RunOutcome {
    let bin_path = target_dir.join(spec.bin);
    assert!(
        bin_path.exists(),
        "missing binary {} (run `cargo build --workspace --bins`)",
        bin_path.display()
    );

    let (master, slave) = open_pty();
    let master_fd = master.as_raw_fd();

    let mut temp_dir: Option<PathBuf> = None;
    let mut _http_thread = None;

    let mut cmd = Command::new(&bin_path);
    cmd.env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .stdout(slave.try_clone().unwrap())
        .stderr(slave.try_clone().unwrap());

    match spec.mode {
        Mode::PipeStdin => {
            cmd.stdin(Stdio::piped());
        }
        Mode::LocalHttpUrl => {
            let tmp = std::env::temp_dir().join(format!(
                "bubbletea_rs_smoke_{}_{}",
                spec.name,
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&tmp);
            std::fs::create_dir_all(&tmp).unwrap();
            let (port, handle) = spawn_local_http_server();
            _http_thread = Some(handle);
            cmd.args(["--url", &format!("http://127.0.0.1:{port}/smoke.bin")])
                .current_dir(&tmp)
                .stdin(slave);
            temp_dir = Some(tmp);
        }
        Mode::Normal | Mode::CtrlCFirst | Mode::Debounce => {
            cmd.stdin(slave);
        }
    }

    // SAFETY: setsid/TIOCSCTTY are async-signal-safe and give the child its own controlling PTY.
    unsafe {
        let is_pipe = matches!(spec.mode, Mode::PipeStdin);
        cmd.pre_exec(move || {
            libc::setsid();
            let tty_fd = if is_pipe { 1 } else { 0 };
            libc::ioctl(tty_fd, libc::TIOCSCTTY as _, 0);
            Ok(())
        });
    }

    let mut child = cmd.spawn().expect("failed to spawn example");
    drop(cmd); // Drop slave copies so EOF is delivered cleanly when child exits.

    if matches!(spec.mode, Mode::PipeStdin) {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(b"Hello from smoke test\n");
            let _ = stdin.flush();
        }
    }

    let collected = Arc::new(Mutex::new(Vec::<u8>::new()));
    let collected_reader = Arc::clone(&collected);
    let reader = std::thread::spawn(move || {
        let mut f = std::fs::File::from(master);
        let mut buf = [0u8; 4096];
        loop {
            match f.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => {
                    collected_reader
                        .lock()
                        .unwrap()
                        .extend_from_slice(&buf[..n]);
                }
                Err(_) => break,
            }
        }
    });

    // Give the example time to render its initial screen (and for progress-download to progress).
    let wait_ms = match spec.mode {
        Mode::LocalHttpUrl => 900,
        _ => 450,
    };
    let mut exited = wait_exit(&mut child, Duration::from_millis(wait_ms));

    // Snapshot what was on screen BEFORE sending quit keys (alt-screen exits restore blank main screen!).
    let snapshot_bytes = collected.lock().unwrap().clone();
    let mut snap_screen = Screen::new();
    snap_screen.feed(&snapshot_bytes);
    let snapshot_screen = snap_screen.render_trimmed();

    let mut hung = false;
    if exited.is_none() {
        if matches!(spec.mode, Mode::Debounce) {
            write_pty(master_fd, b"a");
            exited = wait_exit(&mut child, Duration::from_millis(1800));
        } else {
            let keys: &[&[u8]] = match spec.mode {
                Mode::CtrlCFirst | Mode::PipeStdin => &[b"\x03", b"\x1b", b"q"],
                Mode::Normal | Mode::LocalHttpUrl | Mode::Debounce => &[b"q", b"\x1b", b"\x03"],
            };
            for seq in keys {
                write_pty(master_fd, seq);
                exited = wait_exit(&mut child, Duration::from_millis(350));
                if exited.is_some() {
                    break;
                }
            }
        }
    }

    if exited.is_none() {
        hung = true;
        // SAFETY: kill() with child pid is safe.
        unsafe {
            libc::kill(child.id() as libc::pid_t, libc::SIGTERM);
        }
        exited = wait_exit(&mut child, Duration::from_millis(500));
        if exited.is_none() {
            let _ = child.kill();
            exited = child.wait().ok();
        }
    }

    let _ = reader.join();
    if let Some(tmp) = temp_dir {
        let _ = std::fs::remove_dir_all(tmp);
    }

    let raw = collected.lock().unwrap().clone();
    let mut final_scr = Screen::new();
    final_scr.feed(&raw);
    let final_screen = final_scr.render_trimmed();

    let exit_code = exited.and_then(|s| s.code());
    let raw_str = String::from_utf8_lossy(&raw);

    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    if hung {
        errors.push("HUNG: did not exit on q/Esc/Ctrl+C (required SIGTERM)".to_string());
    }
    if raw_str.contains("panicked at") || raw_str.contains("stack backtrace") {
        errors.push("PANIC detected in output".to_string());
    }
    if let Some(code) = exit_code {
        if code != 0 && code != 130 {
            errors.push(format!("unexpected exit code {code}"));
        }
    }
    let visible = if snapshot_screen.trim().is_empty() {
        &final_screen
    } else {
        &snapshot_screen
    };
    if visible.trim().is_empty() {
        errors.push("empty visible output".to_string());
    }

    // Check for raw LF without CR after entering alt screen or raw-mode cursor movement.
    if let Some(pos) = raw.windows(2).position(|w| w == b"\x1b[") {
        let tail = &raw[pos..];
        let bare_lfs = tail
            .iter()
            .enumerate()
            .filter(|&(idx, &b)| b == b'\n' && (idx == 0 || tail[idx - 1] != b'\r'))
            .count();
        if bare_lfs > 0 {
            warnings.push(format!(
                "{bare_lfs} bare LF (missing CR) byte(s) after ANSI escape"
            ));
        }
    }

    for needle in ["Error:", "Failed to", "No such file"] {
        if visible.contains(needle) {
            warnings.push(format!("output contains {needle:?}"));
        }
    }

    RunOutcome {
        exit_code,
        hung,
        raw,
        snapshot_screen,
        final_screen,
        warnings,
        errors,
    }
}

#[test]
#[ignore = "requires built workspace binaries: run `cargo build --workspace --bins && cargo test --test examples_smoke -- --ignored --nocapture`"]
fn smoke_test_all_examples() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let target_dir = manifest_dir.join("target/debug");
    let report_path = manifest_dir.join("target/example-smoke-report.txt");

    let mut report = String::new();
    let mut failed = Vec::new();
    let mut warned = Vec::new();

    for spec in EXAMPLES {
        let outcome = run_example(spec, &target_dir);
        let status = if !outcome.errors.is_empty() {
            failed.push((spec.name, outcome.errors.clone()));
            "FAIL"
        } else if !outcome.warnings.is_empty() {
            warned.push((spec.name, outcome.warnings.clone()));
            "WARN"
        } else {
            "PASS"
        };

        let line = format!(
            "[{status}] {:<20} exit={:?} bytes={} hung={}",
            spec.name,
            outcome.exit_code,
            outcome.raw.len(),
            outcome.hung
        );
        println!("{line}");
        if !outcome.errors.is_empty() {
            println!("       ERRORS: {}", outcome.errors.join("; "));
        }
        if !outcome.warnings.is_empty() {
            println!("       WARNS:  {}", outcome.warnings.join("; "));
        }

        let _ = writeln!(
            report,
            "============================================================"
        );
        let _ = writeln!(report, "{line}");
        if !outcome.errors.is_empty() {
            let _ = writeln!(report, "ERRORS: {}", outcome.errors.join("; "));
        }
        if !outcome.warnings.is_empty() {
            let _ = writeln!(report, "WARNS:  {}", outcome.warnings.join("; "));
        }
        let _ = writeln!(report, "--- SNAPSHOT (before quit) ---");
        let _ = writeln!(report, "{}", outcome.snapshot_screen);
        if outcome.final_screen != outcome.snapshot_screen {
            let _ = writeln!(report, "--- FINAL SCREEN (after quit) ---");
            let _ = writeln!(report, "{}", outcome.final_screen);
        }
        let _ = writeln!(report);
    }

    let summary = format!(
        "\nSummary: {} total, {} passed, {} warned, {} failed\nReport: {}\n",
        EXAMPLES.len(),
        EXAMPLES.len() - failed.len() - warned.len(),
        warned.len(),
        failed.len(),
        report_path.display()
    );
    println!("{summary}");
    report.push_str(&summary);
    std::fs::write(&report_path, report).expect("write smoke report");

    assert!(failed.is_empty(), "examples failed smoke test: {failed:#?}");
}
