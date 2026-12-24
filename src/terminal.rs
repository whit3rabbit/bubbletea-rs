//! Terminal management and abstraction for bubbletea-rs.
//!
//! This module provides terminal interfaces and implementations for managing
//! terminal state, input/output operations, and feature toggling. It includes
//! both a full-featured terminal implementation using crossterm and a dummy
//! implementation for testing purposes.
//!
//! # Key Components
//!
//! - [`TerminalInterface`]: Trait defining terminal operations
//! - [`Terminal`]: Full crossterm-based terminal implementation
//! - [`DummyTerminal`]: No-op terminal for testing
//!
//! # Features
//!
//! - Raw mode management for capturing all key events
//! - Alternate screen buffer support
//! - Mouse event capture with different motion reporting levels
//! - Focus change reporting
//! - Bracketed paste mode for distinguishing pasted vs typed text
//! - Cursor visibility control
//! - Efficient rendering with buffering

use crate::{Error, MouseMotion};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{
        DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste,
        EnableFocusChange, EnableMouseCapture,
    },
    execute, queue,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::future::Future;
use std::io::{self, Write};
use std::pin::Pin;
use std::sync::Arc;
use tokio::io::AsyncWrite;
use tokio::sync::Mutex;

/// Boxed `Send` future returned by asynchronous [`TerminalInterface`] methods.
pub type TerminalFuture<'a> = Pin<Box<dyn Future<Output = Result<(), Error>> + Send + 'a>>;

/// A trait for abstracting terminal operations.
///
/// This trait provides a unified interface for terminal management across
/// different implementations. It supports both direct terminal access and
/// custom output writers for testing or alternative output destinations.
///
/// # Design Philosophy
///
/// All methods are designed to be idempotent - calling them multiple times
/// with the same parameters should be safe and efficient. Implementations
/// should track state to avoid unnecessary system calls.
///
/// # Example
///
/// ```rust
/// use bubbletea_rs::terminal::{TerminalInterface, Terminal};
/// use bubbletea_rs::Error;
///
/// # async fn example() -> Result<(), Error> {
/// let mut terminal = Terminal::new(None)?;
/// terminal.enter_raw_mode()?;
/// terminal.hide_cursor()?;
/// terminal.render("Hello, world!").await?;
/// terminal.show_cursor()?;
/// terminal.exit_raw_mode()?;
/// # Ok(())
/// # }
/// ```
pub trait TerminalInterface {
    /// Construct a new terminal implementation.
    ///
    /// Accepts an optional asynchronous output writer. When provided, rendering
    /// will write to this writer instead of stdout. This is useful for testing
    /// or redirecting output to files, network streams, or other destinations.
    ///
    /// # Arguments
    ///
    /// * `output_writer` - Optional custom output destination. If `None`, uses stdout.
    ///
    /// # Returns
    ///
    /// A new terminal implementation instance.
    ///
    /// # Errors
    ///
    /// Returns an error if terminal initialization fails or if the output writer
    /// cannot be set up properly.
    fn new(output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>) -> Result<Self, Error>
    where
        Self: Sized;
    /// Enable raw mode (disables canonical input processing).
    ///
    /// Raw mode allows the application to receive all key events immediately
    /// without line buffering or special character processing. This is essential
    /// for interactive TUI applications.
    ///
    /// # Effects
    ///
    /// - Disables line buffering (canonical mode)
    /// - Disables echo of typed characters
    /// - Enables immediate key event delivery
    /// - Disables special character processing (Ctrl+C, Ctrl+Z, etc.)
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal cannot be switched to raw mode.
    fn enter_raw_mode(&mut self) -> Result<(), Error>;
    /// Disable raw mode and restore canonical input processing.
    ///
    /// Restores the terminal to its original state with line buffering,
    /// echo, and special character processing enabled.
    ///
    /// # Effects
    ///
    /// - Re-enables line buffering (canonical mode)
    /// - Re-enables echo of typed characters
    /// - Restores special character processing
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal cannot be restored to canonical mode.
    fn exit_raw_mode(&mut self) -> Result<(), Error>;
    /// Enter the alternate screen buffer.
    ///
    /// Switches to an alternate screen buffer, preserving the current terminal
    /// content. This allows the application to run in a "clean" screen that
    /// can be restored when the application exits.
    ///
    /// # Effects
    ///
    /// - Saves current screen content
    /// - Switches to alternate buffer
    /// - Clears the alternate buffer
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal doesn't support alternate screens
    /// or if the switch fails.
    fn enter_alt_screen(&mut self) -> Result<(), Error>;
    /// Leave the alternate screen buffer.
    ///
    /// Switches back to the main screen buffer, restoring the original
    /// terminal content that was visible before entering alternate screen.
    ///
    /// # Effects
    ///
    /// - Restores original screen content
    /// - Switches back to main buffer
    ///
    /// # Errors
    ///
    /// Returns an error if the switch back to main screen fails.
    fn exit_alt_screen(&mut self) -> Result<(), Error>;
    /// Enable basic mouse capture.
    ///
    /// Enables the terminal to capture mouse events including clicks,
    /// releases, and basic movement. The application will receive mouse
    /// events through the normal input stream.
    ///
    /// # Errors
    ///
    /// Returns an error if mouse capture cannot be enabled.
    fn enable_mouse(&mut self) -> Result<(), Error>;
    /// Enable cell-motion mouse reporting.
    ///
    /// Reports clicks, the wheel, and movement from cell to cell while a button
    /// is held. Hovering is not reported, which makes this much less intensive
    /// than all-motion reporting. On Windows it is the same as that.
    ///
    /// # Errors
    ///
    /// Returns an error if cell-motion mouse reporting cannot be enabled.
    fn enable_mouse_cell_motion(&mut self) -> Result<(), Error>;
    /// Enable high-resolution mouse reporting.
    ///
    /// Enables reporting of all mouse movement, including sub-cell movements.
    /// This provides the highest fidelity mouse tracking but generates many
    /// more events and should be used carefully to avoid overwhelming the
    /// application.
    ///
    /// # Performance Note
    ///
    /// This mode generates significantly more events than other mouse modes.
    /// Use only when precise mouse tracking is required.
    ///
    /// # Errors
    ///
    /// Returns an error if all-motion mouse reporting cannot be enabled.
    fn enable_mouse_all_motion(&mut self) -> Result<(), Error>;
    /// Disable all mouse capture modes.
    ///
    /// Disables mouse event capture and reporting. After calling this,
    /// the terminal will not send mouse events to the application.
    ///
    /// # Errors
    ///
    /// Returns an error if mouse capture cannot be disabled.
    fn disable_mouse(&mut self) -> Result<(), Error>;
    /// Enable terminal focus change reporting.
    ///
    /// Enables the terminal to report when it gains or loses focus.
    /// The application will receive focus/blur events when the terminal
    /// window becomes active or inactive.
    ///
    /// # Use Cases
    ///
    /// - Pausing animations when the terminal loses focus
    /// - Changing display intensity or colors
    /// - Triggering auto-save when focus is lost
    ///
    /// # Errors
    ///
    /// Returns an error if focus reporting cannot be enabled.
    fn enable_focus_reporting(&mut self) -> Result<(), Error>;
    /// Disable terminal focus change reporting.
    ///
    /// Disables focus change event reporting. The terminal will no longer
    /// send focus/blur events to the application.
    ///
    /// # Errors
    ///
    /// Returns an error if focus reporting cannot be disabled.
    fn disable_focus_reporting(&mut self) -> Result<(), Error>;
    /// Enable bracketed paste mode.
    ///
    /// Enables bracketed paste mode, which wraps pasted text in special
    /// escape sequences. This allows the application to distinguish between
    /// text that was typed character-by-character and text that was pasted
    /// as a block.
    ///
    /// # Benefits
    ///
    /// - Prevents auto-indentation from corrupting pasted code
    /// - Allows special handling of large text blocks
    /// - Improves security by identifying untrusted input
    ///
    /// # Errors
    ///
    /// Returns an error if bracketed paste mode cannot be enabled.
    fn enable_bracketed_paste(&mut self) -> Result<(), Error>;
    /// Disable bracketed paste mode.
    ///
    /// Disables bracketed paste mode, returning to normal paste behavior
    /// where pasted text is indistinguishable from typed text.
    ///
    /// # Errors
    ///
    /// Returns an error if bracketed paste mode cannot be disabled.
    fn disable_bracketed_paste(&mut self) -> Result<(), Error>;
    /// Show the cursor if hidden.
    ///
    /// Makes the cursor visible if it was previously hidden. This is typically
    /// called when exiting the application or when cursor visibility is needed
    /// for user input.
    ///
    /// # Errors
    ///
    /// Returns an error if the cursor visibility cannot be changed.
    fn show_cursor(&mut self) -> Result<(), Error>;
    /// Hide the cursor if visible.
    ///
    /// Hides the cursor from view. This is commonly done in TUI applications
    /// to prevent the cursor from interfering with the visual layout or
    /// to create a cleaner appearance.
    ///
    /// # Errors
    ///
    /// Returns an error if the cursor visibility cannot be changed.
    fn hide_cursor(&mut self) -> Result<(), Error>;
    /// Set the terminal window title.
    ///
    /// Does nothing by default, so existing implementations keep compiling.
    fn set_window_title(&mut self, _title: &str) -> Result<(), Error> {
        Ok(())
    }

    /// Clear the visible screen contents.
    ///
    /// Clears the entire visible screen, typically filling it with the
    /// default background color. The cursor position may be reset to
    /// the top-left corner.
    ///
    /// # Errors
    ///
    /// Returns an error if the screen cannot be cleared.
    fn clear(&mut self) -> Result<(), Error>;
    /// Print a line directly to the terminal output, bypassing the renderer.
    ///
    /// Implementations should append a newline (using `\r\n` when in raw mode)
    /// and mark the screen state as invalidated so the next frame redraws cleanly.
    /// Does nothing by default so existing implementations keep compiling.
    fn print_line<'a>(&'a mut self, _text: &'a str) -> TerminalFuture<'a> {
        Box::pin(std::future::ready(Ok(())))
    }
    /// Print pre-formatted text directly to the terminal output without adding
    /// a trailing newline, bypassing the renderer.
    ///
    /// Implementations should mark the screen state as invalidated so the next
    /// frame redraws cleanly. Does nothing by default so existing
    /// implementations keep compiling.
    fn print_formatted<'a>(&'a mut self, _text: &'a str) -> TerminalFuture<'a> {
        Box::pin(std::future::ready(Ok(())))
    }
    /// Forget what is on screen, so the next frame is drawn in full.
    ///
    /// Needed after something else changed the screen, such as a resize.
    /// Does nothing by default, which suits implementations that always draw
    /// the whole frame.
    fn invalidate(&mut self) {}
    /// Render the provided content to the terminal.
    ///
    /// Displays the given content on the terminal screen, starting at the
    /// top-left corner. Implementations may write only what differs from the
    /// previous frame. Newlines in the content will be properly handled
    /// for the target terminal.
    ///
    /// # Arguments
    ///
    /// * `content` - The text content to display. May contain ANSI escape
    ///   sequences for colors and formatting.
    ///
    /// # Performance
    ///
    /// Implementations should buffer output efficiently to minimize the
    /// number of system calls and reduce flicker.
    ///
    /// # Errors
    ///
    /// Returns an error if the content cannot be written to the terminal
    /// or output writer.
    fn render<'a>(&'a mut self, content: &'a str) -> TerminalFuture<'a>;
    /// Get the current terminal size as (columns, rows).
    ///
    /// Returns the current dimensions of the terminal in character cells.
    /// This information is useful for layout calculations and ensuring
    /// content fits within the visible area.
    ///
    /// # Returns
    ///
    /// A tuple of `(width, height)` where:
    /// - `width` is the number of character columns
    /// - `height` is the number of character rows
    ///
    /// # Errors
    ///
    /// Returns an error if the terminal size cannot be determined.
    ///
    /// # Note
    ///
    /// Terminal size can change during program execution due to window
    /// resizing. Applications should handle size change events appropriately.
    fn size(&self) -> Result<(u16, u16), Error>;
}

const INITIAL_RENDER_BUFFER_CAP: usize = 8192;
const MAX_IDLE_RENDER_BUFFER_CAP: usize = 64 * 1024;

/// Shrinks an oversized render buffer back toward its initial capacity after a
/// transient large frame so long-running TUIs do not pin peak memory forever.
fn shrink_render_buffer(buf: &mut Vec<u8>) {
    if buf.capacity() > MAX_IDLE_RENDER_BUFFER_CAP && buf.len().saturating_mul(4) < buf.capacity() {
        buf.shrink_to(buf.len().max(INITIAL_RENDER_BUFFER_CAP));
    }
}

/// Terminal state manager using crossterm for actual terminal control.
///
/// This is the primary terminal implementation that provides full terminal
/// control capabilities through the crossterm library. It maintains state
/// to ensure operations are idempotent and efficient.
///
/// # State Tracking
///
/// The terminal tracks various state flags to avoid unnecessary operations:
/// - Raw mode status
/// - Alternate screen status
/// - Mouse capture status
/// - Focus reporting status
/// - Cursor visibility
///
/// # Performance
///
/// - Uses a pre-allocated render buffer to minimize allocations
/// - Tracks state to avoid redundant terminal operations
/// - Writes only the lines that changed since the last frame. Custom writers
///   get whole frames, because the width of what is behind them is unknown
/// - Efficiently handles newline conversion for cross-platform compatibility
///
/// # Example
///
/// ```rust
/// use bubbletea_rs::terminal::{Terminal, TerminalInterface};
/// use bubbletea_rs::Error;
///
/// # async fn example() -> Result<(), Error> {
/// let mut terminal = Terminal::new(None)?;
///
/// // Set up terminal for TUI mode
/// terminal.enter_raw_mode()?;
/// terminal.enter_alt_screen()?;
/// terminal.hide_cursor()?;
///
/// // Render some content
/// terminal.render("Hello, TUI world!").await?;
///
/// // Clean up (or rely on Drop)
/// terminal.show_cursor()?;
/// terminal.exit_alt_screen()?;
/// terminal.exit_raw_mode()?;
/// # Ok(())
/// # }
/// ```
pub struct Terminal {
    raw_mode: bool,
    alt_screen: bool,
    mouse_motion: MouseMotion,
    focus_reporting: bool,
    /// Whether bracketed paste mode is currently active
    bracketed_paste: bool,
    cursor_visible: bool,
    /// Whether the next frame must clear the whole screen first, because it
    /// holds something other than our last frame
    full_clear: bool,
    /// The frame on screen, kept only if its lines can be redrawn one by one
    last_frame: Option<Frame>,
    output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,
    /// Reusable buffer for string operations to minimize allocations
    render_buffer: Vec<u8>,
}

impl Terminal {
    /// Create a new [`Terminal`] instance.
    ///
    /// If an `output_writer` is provided, rendering is performed by writing to
    /// that asynchronous writer instead of directly to stdout.
    pub fn new(
        output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,
    ) -> Result<Self, Error> {
        Ok(Self {
            raw_mode: false,
            alt_screen: false,
            mouse_motion: MouseMotion::None,
            focus_reporting: false,
            bracketed_paste: false,
            cursor_visible: true,
            full_clear: true,
            last_frame: None,
            output_writer,
            render_buffer: Vec::with_capacity(INITIAL_RENDER_BUFFER_CAP), // Pre-allocate 8KB buffer
        })
    }

    /// Fills `render_buffer` with what turns the screen into `content`. Returns
    /// the frame to compare the next one with, if that is possible.
    fn draw(&mut self, content: &str, size: Option<(u16, u16)>) -> Result<Option<Frame>, Error> {
        self.render_buffer.clear();
        let full_clear = std::mem::replace(&mut self.full_clear, false);
        let last_frame = self.last_frame.take();
        let content = match size {
            Some((_, height)) => last_lines(content, height.into()),
            None => content,
        };

        if let (Some(mut last), false) = (last_frame, full_clear) {
            if Some(last.size) == size
                && draw_changes(&mut self.render_buffer, &last.content, content, last.size.0)
            {
                last.content.clear(); // Keeps the allocation
                last.content.push_str(content);
                if last.content.capacity() > MAX_IDLE_RENDER_BUFFER_CAP
                    && last.content.len().saturating_mul(4) < last.content.capacity()
                {
                    last.content
                        .shrink_to(last.content.len().max(INITIAL_RENDER_BUFFER_CAP));
                }
                return Ok(Some(last));
            }
        }

        if self.output_writer.is_none() && ansi_supported() {
            // The last frame may have left a style open. It must not color this
            // one, whose lines can stay on screen for many frames.
            self.render_buffer.extend_from_slice(b"\x1b[0m");
        }
        if self.output_writer.is_some() {
            self.render_buffer.extend_from_slice(if full_clear {
                b"\x1b[H\x1b[2J".as_slice()
            } else {
                b"\x1b[2;1H\x1b[J\x1b[1;1H\x1b[2K"
            });
        } else if full_clear {
            // `queue!` rather than raw escapes: on consoles without ANSI
            // support crossterm calls the Windows API here instead.
            queue!(self.render_buffer, MoveTo(0, 0), Clear(ClearType::All))?;
        } else {
            // Many terminals save the screen to the scrollback when all of
            // it is cleared, so doing that every frame floods the history.
            // Clearing down from the top left counts as all of it too,
            // hence the first row on its own.
            queue!(
                self.render_buffer,
                MoveTo(0, 1),
                Clear(ClearType::FromCursorDown),
                MoveTo(0, 0),
                Clear(ClearType::CurrentLine)
            )?;
        }

        // Raw mode does not translate newlines.
        for (i, line) in content.split('\n').enumerate() {
            if i > 0 {
                self.render_buffer.extend_from_slice(b"\r\n");
            }
            self.render_buffer
                .extend_from_slice(strip_cr(line).as_bytes());
        }

        Ok(size
            .filter(|&(width, _)| {
                ansi_supported() && content.split('\n').all(|l| is_one_row(strip_cr(l), width))
            })
            .map(|size| Frame {
                content: content.to_owned(),
                size,
            }))
    }

    /// Writes raw text directly to the custom writer or stdout, normalizing
    /// newlines to `\r\n` for terminal output and invalidating the cached frame.
    async fn write_raw_text(&mut self, text: &str, append_newline: bool) -> Result<(), Error> {
        self.render_buffer.clear();
        for (i, line) in text.split('\n').enumerate() {
            if i > 0 {
                self.render_buffer.extend_from_slice(b"\r\n");
            }
            let line = line.strip_suffix('\r').unwrap_or(line);
            self.render_buffer.extend_from_slice(line.as_bytes());
        }
        if append_newline {
            self.render_buffer.extend_from_slice(b"\r\n");
        }
        let result = if let Some(writer) = &self.output_writer {
            use tokio::io::AsyncWriteExt;
            let mut writer = writer.lock().await;
            let mut res = writer.write_all(&self.render_buffer).await;
            if res.is_ok() {
                res = writer.flush().await;
            }
            res
        } else {
            let mut out = io::stdout().lock();
            let mut res = out.write_all(&self.render_buffer);
            if res.is_ok() {
                res = out.flush();
            }
            res
        };
        self.render_buffer.clear();
        shrink_render_buffer(&mut self.render_buffer);
        result?;
        self.last_frame = None;
        self.full_clear = true;
        Ok(())
    }
}

/// A frame in which every line takes up exactly one row of the screen.
struct Frame {
    content: String,
    size: (u16, u16),
}

/// Whether escape sequences can be written in the middle of a frame. Without
/// ANSI support crossterm calls the Windows API at once, ahead of buffered text.
fn ansi_supported() -> bool {
    #[cfg(windows)]
    return crossterm::ansi_support::supports_ansi();
    #[cfg(not(windows))]
    true
}

/// Strips a single trailing `\r` from a line so `\r\n` endings normalize cleanly.
#[inline]
fn strip_cr(line: &str) -> &str {
    line.strip_suffix('\r').unwrap_or(line)
}

/// Writes the lines of `new` that differ from `old`, which is on screen. Leaves
/// the cursor after the last line, where drawing the whole frame would.
///
/// Returns `false`, having written nothing, if that needs a whole frame.
fn draw_changes(out: &mut Vec<u8>, old: &str, new: &str, width: u16) -> bool {
    let mut old_iter = old.split('\n').map(strip_cr);
    let mut old_len = 0usize;
    let mut new_len = 0usize;
    let mut last_line = "";
    let mut last_changed = false;

    for new_line in new.split('\n').map(strip_cr) {
        let old_line = old_iter.next();
        if old_line.is_some() {
            old_len += 1;
        }
        let changed = old_line != Some(new_line);
        // Unchanged lines were checked when they were first drawn.
        if changed && !is_one_row(new_line, width) {
            return false;
        }
        new_len += 1;
        last_line = new_line;
        last_changed = changed;
    }
    old_len += old_iter.count();

    let last = new_len - 1;
    // Restoring the cursor after a line that fills its row is not exact: some
    // terminals put it on the last character instead of behind it.
    let fills_row = !is_one_row(last_line, width.saturating_sub(1));
    let draw_last = old_len != new_len || last_changed || fills_row;
    if !draw_last {
        out.extend_from_slice(b"\x1b7"); // Save the cursor position
    }

    let mut old_iter = old.split('\n').map(strip_cr);
    for (row, new_line) in new.split('\n').map(strip_cr).enumerate().take(last) {
        if old_iter.next() != Some(new_line) {
            // Clears before writing: after a line as wide as the screen the cursor
            // is still on the last column, and clearing would erase what is there.
            let _ = write!(out, "\x1b[{};1H\x1b[K{}", row + 1, new_line);
        }
    }
    if old_len > new_len {
        let _ = write!(out, "\x1b[{};1H\x1b[J", new_len + 1);
    }
    if draw_last {
        let _ = write!(out, "\x1b[{};1H\x1b[K{}", last + 1, last_line);
    } else {
        out.extend_from_slice(b"\x1b8"); // Restore it
    }
    true
}

/// Whether `line` certainly fits on one row and does not affect other rows.
///
/// Errs towards `false`, which only costs drawing the whole frame. So it knows
/// text and styles, and rejects tabs, cursor movement, links and so on.
fn is_one_row(line: &str, width: u16) -> bool {
    let mut columns = 0;
    let mut styles = 0;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        columns += match c {
            '\x1b' => {
                let rest = chars.as_str();
                let Some(end) = rest.find(|c: char| c.is_ascii_alphabetic()) else {
                    return false;
                };
                let (Some(params), b'm') = (rest[..end].strip_prefix('['), rest.as_bytes()[end])
                else {
                    return false;
                };
                if !params
                    .bytes()
                    .all(|b| b.is_ascii_digit() || b == b';' || b == b':')
                {
                    return false;
                }
                styles = open_styles(styles, params);
                chars = rest[end + 1..].chars();
                0
            }
            c if c.is_control() => return false,
            // Common narrow characters. Anything else may be two columns wide.
            '\0'..='\u{10ff}'
            | '\u{2000}'..='\u{22ff}' // Punctuation, arrows, math
            | '\u{2500}'..='\u{25fc}' // Lines, blocks, shapes
            | '\u{2800}'..='\u{28ff}' => 1, // Braille, used by spinners
            _ => 2,
        };
    }
    // A style left open would also color the rows below.
    columns <= usize::from(width) && styles == 0
}

/// Applies the parameters of one `ESC [ ... m` to the set of open styles, which
/// has one bit per kind of style. Bit 0 is for kinds only a full reset closes.
fn open_styles(mut open: u32, params: &str) -> u32 {
    let mut params = params.split(';');
    while let Some(param) = params.next() {
        // `4:3` is a variant of 4, and `38:5:1` a color in one parameter.
        let (code, variant) = match param.split_once(':') {
            Some((code, _)) => (code, true),
            None => (param, false),
        };
        let parsed = if code.is_empty() {
            0
        } else {
            match code.parse::<u32>() {
                Ok(n) => n,
                Err(_) => {
                    open |= 1;
                    continue;
                }
            }
        };
        match parsed {
            0 => open = 0,
            1 | 2 => open |= 1 << 2,
            code @ 3..=9 => open |= 1 << if code == 6 { 5 } else { code },
            21 => open |= 1 << 4, // Double underline
            22 => open &= !(1 << 2),
            code @ (23..=25 | 27..=29) => open &= !(1 << (code - 20)),
            code @ (30..=38 | 90..=97 | 40..=48 | 100..=107) => {
                let background = matches!(code, 40..=48 | 100..=107);
                open |= 1 << if background { 11 } else { 10 };
                if matches!(code, 38 | 48) && !variant {
                    // The color's own numbers are not styles.
                    let numbers = if params.next() == Some("2") { 3 } else { 1 };
                    params.by_ref().take(numbers).for_each(drop);
                }
            }
            39 => open &= !(1 << 10),
            49 => open &= !(1 << 11),
            58 if !variant => {
                open |= 1;
                let numbers = if params.next() == Some("2") { 3 } else { 1 };
                params.by_ref().take(numbers).for_each(drop);
            }
            _ => open |= 1,
        }
    }
    open
}

impl TerminalInterface for Terminal {
    fn new(output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>) -> Result<Self, Error>
    where
        Self: Sized,
    {
        Ok(Self {
            raw_mode: false,
            alt_screen: false,
            mouse_motion: MouseMotion::None,
            focus_reporting: false,
            bracketed_paste: false,
            cursor_visible: true,
            full_clear: true,
            last_frame: None,
            output_writer,
            render_buffer: Vec::with_capacity(8192),
        })
    }

    fn enter_raw_mode(&mut self) -> Result<(), Error> {
        if !self.raw_mode {
            if self.output_writer.is_none() {
                terminal::enable_raw_mode()?;
            }
            self.raw_mode = true;
            self.full_clear = true;
        }
        Ok(())
    }

    fn exit_raw_mode(&mut self) -> Result<(), Error> {
        if self.raw_mode {
            if self.output_writer.is_none() {
                terminal::disable_raw_mode()?;
            }
            self.raw_mode = false;
        }
        Ok(())
    }

    fn enter_alt_screen(&mut self) -> Result<(), Error> {
        if !self.alt_screen {
            if self.output_writer.is_none() {
                execute!(io::stdout(), EnterAlternateScreen)?;
                // Clear the alternate screen buffer immediately after entering
                execute!(io::stdout(), terminal::Clear(terminal::ClearType::All))?;
                io::stdout().flush()?;
            }
            self.alt_screen = true;
            self.full_clear = true;
        }
        Ok(())
    }

    fn exit_alt_screen(&mut self) -> Result<(), Error> {
        if self.alt_screen {
            if self.output_writer.is_none() {
                execute!(io::stdout(), LeaveAlternateScreen)?;
                io::stdout().flush()?;
            }
            self.alt_screen = false;
            self.full_clear = true;
        }
        Ok(())
    }

    fn enable_mouse(&mut self) -> Result<(), Error> {
        if !matches!(self.mouse_motion, MouseMotion::All) {
            if self.output_writer.is_none() {
                execute!(io::stdout(), EnableMouseCapture)?;
            }
            self.mouse_motion = MouseMotion::All;
        }
        Ok(())
    }

    fn enable_mouse_cell_motion(&mut self) -> Result<(), Error> {
        // Crossterm reads the mouse through the Windows API there, which has no
        // such mode.
        #[cfg(windows)]
        self.enable_mouse()?;
        // Crossterm only offers all motion (1003), so these are its sequences
        // without that one. It goes first, since turning it off may turn off
        // mouse reports altogether.
        #[cfg(not(windows))]
        if !matches!(self.mouse_motion, MouseMotion::Cell) {
            if self.output_writer.is_none() {
                let mut out = io::stdout().lock();
                out.write_all(b"\x1b[?1003l\x1b[?1000h\x1b[?1002h\x1b[?1015h\x1b[?1006h")?;
                out.flush()?;
            }
            self.mouse_motion = MouseMotion::Cell;
        }
        Ok(())
    }

    fn enable_mouse_all_motion(&mut self) -> Result<(), Error> {
        self.enable_mouse()
    }

    fn disable_mouse(&mut self) -> Result<(), Error> {
        if !matches!(self.mouse_motion, MouseMotion::None) {
            if self.output_writer.is_none() {
                execute!(io::stdout(), DisableMouseCapture)?;
            }
            self.mouse_motion = MouseMotion::None;
        }
        Ok(())
    }

    fn enable_focus_reporting(&mut self) -> Result<(), Error> {
        if !self.focus_reporting {
            if self.output_writer.is_none() {
                execute!(io::stdout(), EnableFocusChange)?;
            }
            self.focus_reporting = true;
        }
        Ok(())
    }

    fn disable_focus_reporting(&mut self) -> Result<(), Error> {
        if self.focus_reporting {
            if self.output_writer.is_none() {
                execute!(io::stdout(), DisableFocusChange)?;
            }
            self.focus_reporting = false;
        }
        Ok(())
    }

    fn enable_bracketed_paste(&mut self) -> Result<(), Error> {
        if !self.bracketed_paste {
            if self.output_writer.is_none() {
                execute!(io::stdout(), EnableBracketedPaste)?;
            }
            self.bracketed_paste = true;
        }
        Ok(())
    }

    fn disable_bracketed_paste(&mut self) -> Result<(), Error> {
        if self.bracketed_paste {
            if self.output_writer.is_none() {
                execute!(io::stdout(), DisableBracketedPaste)?;
            }
            self.bracketed_paste = false;
        }
        Ok(())
    }

    fn show_cursor(&mut self) -> Result<(), Error> {
        if !self.cursor_visible {
            if self.output_writer.is_none() {
                execute!(io::stdout(), Show)?;
            }
            self.cursor_visible = true;
        }
        Ok(())
    }

    fn hide_cursor(&mut self) -> Result<(), Error> {
        if self.cursor_visible {
            if self.output_writer.is_none() {
                execute!(io::stdout(), Hide)?;
            }
            self.cursor_visible = false;
        }
        Ok(())
    }

    fn clear(&mut self) -> Result<(), Error> {
        self.full_clear = true;
        self.last_frame = None;
        if self.output_writer.is_none() {
            execute!(io::stdout(), terminal::Clear(terminal::ClearType::All))?;
        }
        Ok(())
    }

    fn print_line<'a>(&'a mut self, text: &'a str) -> TerminalFuture<'a> {
        Box::pin(self.write_raw_text(text, true))
    }

    fn print_formatted<'a>(&'a mut self, text: &'a str) -> TerminalFuture<'a> {
        Box::pin(self.write_raw_text(text, false))
    }

    fn set_window_title(&mut self, title: &str) -> Result<(), Error> {
        if self.output_writer.is_none() {
            execute!(io::stdout(), terminal::SetTitle(title))?;
        }
        Ok(())
    }

    fn invalidate(&mut self) {
        self.last_frame = None;
    }

    fn render<'a>(&'a mut self, content: &'a str) -> TerminalFuture<'a> {
        // Only for stdout: the size says nothing about a custom writer.
        let size = match self.output_writer {
            Some(_) => None,
            None => terminal::size().ok(),
        };
        // Build the whole frame first and write it once. Flushing the clear
        // separately shows a blank screen between frames, which flickers.
        let frame = match self.draw(content, size) {
            Ok(frame) => frame,
            Err(err) => return Box::pin(std::future::ready(Err(err))),
        };

        if let Some(writer) = self.output_writer.clone() {
            let buf = &mut self.render_buffer;
            let last_frame = &mut self.last_frame;
            Box::pin(async move {
                use tokio::io::AsyncWriteExt;

                // One lock for write and flush, so other holders cannot interleave.
                let mut writer = writer.lock().await;
                let mut res = writer.write_all(buf).await;
                if res.is_ok() {
                    res = writer.flush().await;
                }
                buf.clear();
                shrink_render_buffer(buf);
                res?;
                // Only now: after a failed write the screen is unknown.
                *last_frame = frame;
                Ok(())
            })
        } else {
            let result = (|| -> Result<(), Error> {
                let mut out = io::stdout().lock();
                out.write_all(&self.render_buffer)?;
                out.flush()?;
                Ok(())
            })();
            self.render_buffer.clear();
            shrink_render_buffer(&mut self.render_buffer);
            if result.is_ok() {
                self.last_frame = frame;
            }
            Box::pin(std::future::ready(result))
        }
    }

    fn size(&self) -> Result<(u16, u16), Error> {
        let (width, height) = terminal::size()?;
        Ok((width, height))
    }
}

/// The last `height` lines of `content`, or all of it if `height` is 0.
///
/// Extra lines would scroll the screen on every frame. Dropping them from the
/// top keeps what is visible the same, and is what Go does.
fn last_lines(content: &str, height: usize) -> &str {
    if height == 0 {
        return content;
    }
    match content.rmatch_indices('\n').nth(height - 1) {
        Some((newline, _)) => &content[newline + 1..],
        None => content,
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if self.output_writer.is_some() {
            return;
        }
        if !self.cursor_visible {
            let _ = execute!(io::stdout(), Show);
        }
        if !matches!(self.mouse_motion, MouseMotion::None) {
            let _ = execute!(io::stdout(), DisableMouseCapture);
        }
        if self.focus_reporting {
            let _ = execute!(io::stdout(), DisableFocusChange);
        }
        if self.bracketed_paste {
            let _ = execute!(io::stdout(), DisableBracketedPaste);
        }
        if self.alt_screen {
            let _ = execute!(io::stdout(), LeaveAlternateScreen);
            let _ = io::stdout().flush();
        }
        if self.raw_mode {
            let _ = terminal::disable_raw_mode();
        }
    }
}

/// A no-op terminal implementation useful for tests and headless operation.
///
/// This terminal implementation provides the `TerminalInterface` without
/// actually performing any terminal operations. It's designed for testing,
/// headless environments, or situations where terminal control is not needed.
///
/// # Use Cases
///
/// - Unit testing TUI applications without requiring a real terminal
/// - Running applications in headless environments
/// - Debugging and development scenarios
/// - Performance testing without terminal I/O overhead
///
/// # Behavior
///
/// - All terminal control methods return success without doing anything
/// - `render()` writes to the output writer if provided, otherwise does nothing
/// - `size()` returns `(0, 0)` as a placeholder
///
/// # Example
///
/// ```rust
/// use bubbletea_rs::terminal::{DummyTerminal, TerminalInterface};
/// use bubbletea_rs::Error;
/// use std::sync::Arc;
/// use tokio::sync::Mutex;
///
/// # async fn example() -> Result<(), Error> {
/// // Create with no output (all operations are no-ops)
/// let mut dummy = DummyTerminal::new(None)?;
///
/// // These all succeed but do nothing
/// dummy.enter_raw_mode()?;
/// dummy.hide_cursor()?;
/// dummy.render("This won't be displayed").await?;
/// # Ok(())
/// # }
/// ```
pub struct DummyTerminal {
    output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,
}

impl TerminalInterface for DummyTerminal {
    fn new(
        output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,
    ) -> Result<Self, Error> {
        Ok(Self { output_writer })
    }
    fn enter_raw_mode(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn exit_raw_mode(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn enter_alt_screen(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn exit_alt_screen(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn enable_mouse(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn enable_mouse_cell_motion(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn enable_mouse_all_motion(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn disable_mouse(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn enable_focus_reporting(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn disable_focus_reporting(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn enable_bracketed_paste(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn disable_bracketed_paste(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn show_cursor(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn hide_cursor(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn clear(&mut self) -> Result<(), Error> {
        Ok(())
    }
    fn print_line<'a>(&'a mut self, text: &'a str) -> TerminalFuture<'a> {
        Box::pin(async move {
            if let Some(writer) = &mut self.output_writer {
                use tokio::io::AsyncWriteExt;
                let mut writer = writer.lock().await;
                writer.write_all(text.as_bytes()).await?;
                writer.write_all(b"\n").await?;
                writer.flush().await?;
            }
            Ok(())
        })
    }
    fn print_formatted<'a>(&'a mut self, text: &'a str) -> TerminalFuture<'a> {
        Box::pin(async move {
            if let Some(writer) = &mut self.output_writer {
                use tokio::io::AsyncWriteExt;
                let mut writer = writer.lock().await;
                writer.write_all(text.as_bytes()).await?;
                writer.flush().await?;
            }
            Ok(())
        })
    }
    fn render<'a>(&'a mut self, content: &'a str) -> TerminalFuture<'a> {
        Box::pin(async move {
            if let Some(writer) = &mut self.output_writer {
                use tokio::io::AsyncWriteExt;
                let mut writer = writer.lock().await;
                writer.write_all(content.as_bytes()).await?;
                writer.flush().await?;
            }
            Ok(())
        })
    }
    fn size(&self) -> Result<(u16, u16), Error> {
        Ok((0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tiny terminal: enough to check that drawing only the changes looks
    /// the same as drawing every frame in full.
    #[derive(Clone, PartialEq, Debug)]
    struct Screen {
        width: usize,
        cells: Vec<Vec<(char, String)>>,
        /// The column may equal `width`: the next character wraps.
        cursor: (usize, usize),
        saved: (usize, usize),
        style: String,
    }

    impl Screen {
        fn new(width: usize, height: usize) -> Self {
            // Junk, so that a frame which relies on a blank screen fails.
            Self {
                width,
                cells: vec![vec![('#', String::new()); width]; height],
                cursor: (0, 0),
                saved: (0, 0),
                style: String::new(),
            }
        }

        fn blank(&mut self, row: usize, from: usize) {
            for cell in &mut self.cells[row][from.min(self.width - 1)..] {
                *cell = (' ', String::new());
            }
        }

        fn write(&mut self, bytes: &[u8]) {
            let text = std::str::from_utf8(bytes).unwrap();
            let height = self.cells.len();
            let mut chars = text.chars();
            while let Some(c) = chars.next() {
                match c {
                    '\r' => self.cursor.1 = 0,
                    '\n' if self.cursor.0 + 1 < height => self.cursor.0 += 1,
                    '\n' => {
                        self.cells.remove(0);
                        self.cells.push(vec![(' ', String::new()); self.width]);
                    }
                    '\x1b' => match chars.next().unwrap() {
                        '7' => self.saved = self.cursor,
                        // Like tmux, which forgets that the next character wraps.
                        '8' => self.cursor = (self.saved.0, self.saved.1.min(self.width - 1)),
                        '[' => {
                            let rest = chars.as_str();
                            let end = rest.find(|c: char| c.is_ascii_alphabetic()).unwrap();
                            let params = &rest[..end];
                            let (row, column) = self.cursor;
                            match &rest[end..=end] {
                                "H" => {
                                    let mut at = params.split(';').map(|n| n.parse().unwrap_or(1));
                                    let row: usize = at.next().unwrap_or(1);
                                    assert!(row <= height, "row {row} is off the screen");
                                    self.cursor = (row - 1, at.next().unwrap_or(1) - 1);
                                }
                                "K" if params == "2" => self.blank(row, 0),
                                "K" => self.blank(row, column),
                                "J" if params == "2" => (0..height).for_each(|r| self.blank(r, 0)),
                                "J" => {
                                    self.blank(row, column);
                                    (row + 1..height).for_each(|r| self.blank(r, 0));
                                }
                                "m" if matches!(params, "" | "0") => self.style.clear(),
                                "m" => self.style.push_str(&format!("[{params}]")),
                                other => panic!("unexpected sequence {params}{other}"),
                            }
                            chars = rest[end + 1..].chars();
                        }
                        other => panic!("unexpected escape {other}"),
                    },
                    c => {
                        let columns = if c == '世' { 2 } else { 1 };
                        if self.cursor.1 + columns > self.width {
                            self.write(b"\r\n");
                        }
                        let (row, column) = self.cursor;
                        self.cells[row][column] = (c, self.style.clone());
                        if columns == 2 {
                            self.cells[row][column + 1] = ('_', self.style.clone());
                        }
                        self.cursor.1 += columns;
                    }
                }
            }
        }
    }

    const SIZE: (u16, u16) = (12, 5);

    fn terminal() -> Terminal {
        <Terminal as TerminalInterface>::new(None).unwrap()
    }

    /// Draws `view` like `render()` does, and returns the bytes.
    fn frame(terminal: &mut Terminal, view: &str, size: (u16, u16)) -> Vec<u8> {
        terminal.last_frame = terminal.draw(view, Some(size)).unwrap();
        terminal.render_buffer.clone()
    }

    /// Checks each frame of a sequence against drawing it on a fresh screen.
    fn assert_same_as_full_frames(views: &[&str]) {
        let mut terminal_ = terminal();
        let mut screen = Screen::new(SIZE.0.into(), SIZE.1.into());
        for (i, view) in views.iter().enumerate() {
            screen.write(&frame(&mut terminal_, view, SIZE));
            let mut expected = Screen::new(SIZE.0.into(), SIZE.1.into());
            expected.write(&frame(&mut terminal(), view, SIZE));
            // Only the visible state counts.
            expected.saved = screen.saved;
            assert_eq!(screen, expected, "frame {i} of {views:?}");
        }
    }

    #[test]
    fn only_changed_lines_are_written() {
        let mut t = terminal();
        frame(&mut t, "one\ntwo\nthree", SIZE);
        assert_eq!(
            frame(&mut t, "one\n2\nthree", SIZE),
            b"\x1b7\x1b[2;1H\x1b[K2\x1b8"
        );
        assert_eq!(frame(&mut t, "one\n2\n3", SIZE), b"\x1b[3;1H\x1b[K3");
        assert_eq!(
            frame(&mut t, "one\n2", SIZE),
            b"\x1b[3;1H\x1b[J\x1b[2;1H\x1b[K2"
        );
    }

    #[test]
    fn a_resize_or_other_output_forces_a_whole_frame() {
        let is_whole = |bytes: &[u8]| bytes.ends_with(b"one\r\ntwo");
        let mut t = terminal();
        assert!(is_whole(&frame(&mut t, "one\ntwo", SIZE)));
        assert!(!is_whole(&frame(&mut t, "one\ntwo", SIZE)));
        assert!(is_whole(&frame(&mut t, "one\ntwo", (20, 5))));
        // Resized back and forth: the size alone does not show it.
        t.invalidate();
        assert!(is_whole(&frame(&mut t, "one\ntwo", (20, 5))));
        t.full_clear = true;
        assert!(is_whole(&frame(&mut t, "one\ntwo", (20, 5))));
    }

    #[test]
    fn hand_picked_sequences_look_like_full_frames() {
        let full = "123456789012"; // Exactly as wide as the screen
        let long = "1234567890123456"; // Wraps, which moves the rows below
        let red = "\x1b[31mred\nstill\x1b[0m"; // Spans two lines
        for views in [
            &["a\nb\nc", "a\nB\nc", "a\nB\nc\nd", "x"][..],
            &["a\nb\n", "a\nb", "", "\n\n", "a"],
            &[
                &format!("{full}\nb\n{full}"),
                &format!("{full}\nB\n{full}"),
                full,
            ],
            &[
                "a\nb\nc",
                &format!("{long}\nb\nc"),
                &format!("{long}\nb\nC"),
                "a\nb\nc",
            ],
            &[
                &format!("a\n{red}\nz"),
                &format!("b\n{red}\nz"),
                "b\nred\nstill\nz",
            ],
            &["1\n2\n3\n4\n5\n6\n7", "1\n2\n3\n4\n5\n6\n8", "1\n2"],
            &[
                "世世世世世世\nb",
                "世世世世世世\nc",
                "世世世世世世世\nc",
                "a\nc",
            ],
        ] {
            assert_same_as_full_frames(views);
        }
    }

    #[test]
    fn random_sequences_look_like_full_frames() {
        let lines = [
            "",
            "short",
            "123456789012",
            "1234567890123",
            "世世世",
            "世世世世世世世",
            "\x1b[1;31mred\x1b[0m",
            "\x1b[42mleft open",
            "plain\x1b[0m",
        ];
        let mut seed = 1u64;
        let mut random = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 33) as usize % n
        };
        for _ in 0..500 {
            let mut view: Vec<&str> = vec![""; 1 + random(7)];
            let views: Vec<String> = (0..12)
                .map(|_| {
                    if random(4) == 0 {
                        view.resize(1 + random(7), "new");
                    }
                    let row = random(view.len());
                    // Mostly lines that fit, so that most frames are partial.
                    let choices = if random(4) == 0 { lines.len() } else { 3 };
                    view[row] = lines[random(choices)];
                    view.join("\n")
                })
                .collect();
            assert_same_as_full_frames(&views.iter().map(String::as_str).collect::<Vec<_>>());
        }
    }

    #[test]
    fn is_one_row_only_accepts_self_contained_lines() {
        for ok in [
            "",
            "123456789012",
            "────────────",
            "\x1b[38;5;1mred\x1b[39m",
            "\x1b[1;38;2;0;0;0;48;5;22mx\x1b[22;39;49m",
            "\x1b[4:3mcurly\x1b[24m",
            "\x1b[38:5:1mred\x1b[m",
            "\x1b[1mbold\x1b[31mred\x1b[0m",
        ] {
            assert!(is_one_row(ok, 12), "{ok:?}");
        }
        for not_ok in [
            "1234567890123",
            "世世世世世世世",
            "a\tb",
            "a\rb",
            "\x1b[31mred",
            "\x1b[31mred\x1b[49m",
            "\x1b[1;31mred\x1b[39m",
            "\x1b[38;5;0mblack",
            "\x1b[38;2;0;0;0mblack",
            "\x1b[53moverlined\x1b[39m",
            "\x1b[2Aup",
            "\x1b]8;;http://m\x07link\x1b]8;;\x07",
            "\x1b[31mred\x1b[?0m",
            "\x1b[31mred\x1b[>4;2m",
            "\x1b[31mred\x1b[=1m",
            "\x1b[31mred\x1b[foom",
            "\x1b",
        ] {
            assert!(!is_one_row(not_ok, 12), "{not_ok:?}");
        }
    }

    #[test]
    fn last_lines_drops_from_the_top() {
        assert_eq!(last_lines("a\nb\nc", 2), "b\nc");
        assert_eq!(last_lines("a\nb\nc", 3), "a\nb\nc");
        assert_eq!(last_lines("a\nb\nc", 9), "a\nb\nc");
        // The cursor ends on the empty last line, so it takes up a row too.
        assert_eq!(last_lines("a\nb\n", 2), "b\n");
        assert_eq!(last_lines("", 1), "");
        assert_eq!(last_lines("a\nb", 0), "a\nb");
    }

    #[test]
    fn crlf_views_normalize_and_diff_in_place() {
        let mut t = terminal();
        assert!(frame(&mut t, "one\r\ntwo\r\nthree", SIZE).ends_with(b"one\r\ntwo\r\nthree"));
        assert_eq!(
            frame(&mut t, "one\r\n2\r\nthree", SIZE),
            b"\x1b7\x1b[2;1H\x1b[K2\x1b8"
        );
    }

    #[test]
    fn oversized_render_buffer_shrinks_after_small_frame() {
        let mut t = terminal();
        let big = "x".repeat(200_000);
        let _ = t.draw(&big, None);
        assert!(t.render_buffer.capacity() > MAX_IDLE_RENDER_BUFFER_CAP);

        let _ = t.draw("small", None);
        t.render_buffer.clear();
        shrink_render_buffer(&mut t.render_buffer);
        assert!(t.render_buffer.capacity() <= MAX_IDLE_RENDER_BUFFER_CAP);
    }
}
