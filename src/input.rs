//! Input handling system for the Bubble Tea TUI framework.
//!
//! This module provides the core input processing functionality for `bubbletea-rs`.
//! It is responsible for reading terminal events (keyboard, mouse, resize, focus, paste)
//! and converting them into messages that can be processed by the application's model
//! following the Model-View-Update (MVU) pattern.
//!
//! # Key Components
//!
//! - [`InputHandler`] - The main event processor that runs the input loop
//! - [`InputSource`] - Enum defining different input sources (terminal or custom)
//!
//! # Examples
//!
//! Basic usage with terminal input:
//!
//! ```rust
//! use bubbletea_rs::input::{InputHandler, InputSource};
//! use tokio::sync::mpsc;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let (tx, rx) = mpsc::unbounded_channel();
//! let input_handler = InputHandler::new(tx);
//!
//! // Start the input processing loop
//! tokio::spawn(async move {
//!     input_handler.run().await
//! });
//! # Ok(())
//! # }
//! ```
//!
//! Using a custom input source:
//!
//! ```rust
//! use bubbletea_rs::input::{InputHandler, InputSource};
//! use tokio::sync::mpsc;
//! use std::pin::Pin;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let (tx, rx) = mpsc::unbounded_channel();
//! let custom_reader = Box::pin(std::io::Cursor::new("hello\n"));
//! let input_source = InputSource::Custom(custom_reader);
//! let input_handler = InputHandler::with_source(tx, input_source);
//!
//! // Process input from the custom source
//! input_handler.run().await?;
//! # Ok(())
//! # }
//! ```

use crate::{Error, KeyMsg, MouseMsg, WindowSizeMsg};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};

/// Represents different input sources that the `InputHandler` can read from.
///
/// This enum allows the program to read input from either the standard crossterm
/// event stream (for regular terminal input) or from a custom async reader.
pub enum InputSource {
    /// Standard terminal input using crossterm's event stream.
    /// This is the default and handles keyboard, mouse, and resize events.
    Terminal,

    /// Custom input reader that implements `AsyncRead + Send + Unpin`.
    /// This allows reading input from files, network streams, or other sources.
    /// The reader provides UTF-8 text. Keys are sent as soon as they are read.
    Custom(Pin<Box<dyn AsyncRead + Send + Unpin>>),
}

/// `InputHandler` is responsible for processing terminal events and sending them
/// as messages to the `Program`'s event loop.
///
/// It continuously reads events from the `crossterm` event stream and converts
/// them into appropriate `Msg` types.
pub struct InputHandler {
    /// The sender half of an MPSC channel used to send messages
    /// to the `Program`'s event loop.
    pub event_tx: crate::event::EventSender,

    /// The input source to read from.
    pub input_source: InputSource,
}

impl InputHandler {
    /// Creates a new `InputHandler` with the given message sender using terminal input.
    ///
    /// This constructor sets up the input handler to read from the standard terminal
    /// using crossterm's event stream. This is the most common usage pattern.
    ///
    /// # Arguments
    ///
    /// * `event_tx` - An `EventSender` to send processed events to the main program loop
    ///
    /// # Examples
    ///
    /// ```rust
    /// use bubbletea_rs::input::InputHandler;
    /// use tokio::sync::mpsc;
    ///
    /// let (tx, rx) = mpsc::unbounded_channel();
    /// let input_handler = InputHandler::new(tx);
    /// ```
    pub fn new<T>(event_tx: T) -> Self
    where
        T: Into<crate::event::EventSender>,
    {
        Self {
            event_tx: event_tx.into(),
            input_source: InputSource::Terminal,
        }
    }

    /// Creates a new `InputHandler` with a custom input source.
    ///
    /// This constructor allows you to specify a custom input source instead of
    /// the default terminal input. This is useful for testing, reading from files,
    /// or processing input from network streams.
    ///
    /// # Arguments
    ///
    /// * `event_tx` - An `EventSender` to send processed events to the main program loop
    /// * `input_source` - The `InputSource` to read from (terminal or custom reader)
    ///
    /// # Examples
    ///
    /// Reading from a file:
    ///
    /// ```rust
    /// use bubbletea_rs::input::{InputHandler, InputSource};
    /// use tokio::sync::mpsc;
    /// use std::pin::Pin;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, rx) = mpsc::unbounded_channel();
    /// let file_content = std::io::Cursor::new("test input\n");
    /// let custom_source = InputSource::Custom(Box::pin(file_content));
    /// let input_handler = InputHandler::with_source(tx, custom_source);
    /// # Ok(())
    /// # }
    /// ```
    pub fn with_source<T>(event_tx: T, input_source: InputSource) -> Self
    where
        T: Into<crate::event::EventSender>,
    {
        Self {
            event_tx: event_tx.into(),
            input_source,
        }
    }

    /// Runs the input handler loop asynchronously.
    ///
    /// This method continuously reads events from the configured input source
    /// and processes them until the loop terminates. It converts raw terminal
    /// events into typed `Msg` objects and sends them through the event channel
    /// to the main program loop.
    ///
    /// The loop terminates when:
    /// - The event sender channel is closed (receiver dropped)
    /// - An I/O error occurs while reading input
    /// - EOF is reached for custom input sources
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` on normal termination, or an `Error` if an I/O error occurs.
    ///
    /// # Errors
    ///
    /// This function returns an error if:
    /// - There's an I/O error reading from the input source
    /// - The underlying crossterm event stream encounters an error
    ///
    /// # Examples
    ///
    /// ```rust
    /// use bubbletea_rs::input::InputHandler;
    /// use tokio::sync::mpsc;
    ///
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// let (tx, mut rx) = mpsc::unbounded_channel();
    /// let input_handler = InputHandler::new(tx);
    ///
    /// // Run the input handler in a separate task
    /// let input_task = tokio::spawn(async move {
    ///     input_handler.run().await
    /// });
    ///
    /// // Process incoming messages
    /// while let Some(msg) = rx.recv().await {
    ///     // Handle the message...
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn run(self) -> Result<(), Error> {
        let event_tx = self.event_tx;
        match self.input_source {
            InputSource::Terminal => Self::run_terminal_input(event_tx).await,
            InputSource::Custom(reader) => Self::run_custom_input(event_tx, reader).await,
        }
    }

    /// Runs the terminal input handler using crossterm's polling reader on a
    /// blocking task (avoiding `crossterm/event-stream` and `futures-core`).
    ///
    /// This method processes standard terminal events including:
    /// - Keyboard input (keys and modifiers)
    /// - Mouse events (clicks, movements, scrolling)
    /// - Terminal resize events
    /// - Focus gained/lost events
    /// - Paste events (when bracketed paste is enabled)
    ///
    /// # Arguments
    ///
    /// * `event_tx` - Channel sender for dispatching processed events
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` when input ends normally, or an `Error` if there's an
    /// I/O error reading from the terminal.
    ///
    /// # Errors
    ///
    /// Returns an error if crossterm encounters an I/O error.
    async fn run_terminal_input(event_tx: crate::event::EventSender) -> Result<(), Error> {
        struct StopOnDrop {
            stop: Arc<AtomicBool>,
            notify: Arc<tokio::sync::Notify>,
        }
        impl Drop for StopOnDrop {
            fn drop(&mut self) {
                self.stop.store(true, Ordering::Release);
                self.notify.notify_waiters();
            }
        }

        let stop = Arc::new(AtomicBool::new(false));
        let stop_notify = Arc::new(tokio::sync::Notify::new());
        let _guard = StopOnDrop {
            stop: Arc::clone(&stop),
            notify: Arc::clone(&stop_notify),
        };
        let handle = tokio::runtime::Handle::current();

        let task = tokio::task::spawn_blocking(move || -> Result<(), Error> {
            loop {
                if stop.load(Ordering::Acquire) || event_tx.is_closed() {
                    return Ok(());
                }
                if !event::poll(Duration::from_millis(50)).map_err(Error::Io)? {
                    continue;
                }
                let ev = event::read().map_err(Error::Io)?;
                let msg: crate::Msg = match ev {
                    Event::Key(key_event) => {
                        // Windows, and terminals with the kitty keyboard protocol
                        // enabled, also report releases. Forwarding them would
                        // double every key.
                        if key_event.kind == KeyEventKind::Release {
                            continue;
                        }
                        Box::new(KeyMsg {
                            key: key_event.code,
                            modifiers: key_event.modifiers,
                        })
                    }
                    Event::Mouse(mouse_event) => Box::new(MouseMsg {
                        x: mouse_event.column,
                        y: mouse_event.row,
                        button: mouse_event.kind,
                        modifiers: mouse_event.modifiers,
                    }),
                    Event::Resize(width, height) => Box::new(WindowSizeMsg { width, height }),
                    Event::FocusGained => Box::new(crate::FocusMsg),
                    Event::FocusLost => Box::new(crate::BlurMsg),
                    Event::Paste(pasted_text) => Box::new(crate::event::PasteMsg(pasted_text)),
                };

                match event_tx.try_send_or_return(msg) {
                    Ok(()) => {}
                    Err((Error::ChannelClosed, _)) => return Ok(()),
                    Err((_, msg)) => {
                        let sent = handle.block_on(async {
                            use std::future::Future;
                            use std::task::Poll;

                            let mut notified = std::pin::pin!(stop_notify.notified());
                            // Register waiter before checking `stop` to avoid missed wakeups.
                            notified.as_mut().enable();
                            if stop.load(Ordering::Acquire) {
                                return false;
                            }
                            let mut send = std::pin::pin!(event_tx.send_wait(msg));
                            std::future::poll_fn(|cx| {
                                if notified.as_mut().poll(cx).is_ready() {
                                    return Poll::Ready(false);
                                }
                                if let Poll::Ready(res) = send.as_mut().poll(cx) {
                                    return Poll::Ready(res.is_ok());
                                }
                                Poll::Pending
                            })
                            .await
                        });
                        if !sent {
                            return Ok(());
                        }
                    }
                }
            }
        });

        match task.await {
            Ok(res) => res,
            Err(_) => Ok(()),
        }
    }

    /// Runs the custom input handler from an async reader.
    ///
    /// This method reads text from a custom async reader and converts it into
    /// individual `KeyMsg` events as it arrives. Each character becomes a separate
    /// key event, and `\n`, `\r` and `\r\n` each become an `Enter` key event.
    /// Escape sequences are not decoded: they arrive character by character.
    ///
    /// This is primarily intended for testing and scenarios where you need to
    /// simulate keyboard input from a file or other source.
    ///
    /// # Arguments
    ///
    /// * `event_tx` - Channel sender for dispatching processed events
    /// * `reader` - The async reader to read input from
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` when EOF is reached or the event channel is closed,
    /// or an `Error` if there's an I/O error reading from the source.
    ///
    /// # Errors
    ///
    /// Returns an error if there's an I/O error reading from the async reader.
    ///
    /// # Examples
    ///
    /// The input "hello\n" would generate the following key events:
    /// - `KeyMsg { key: KeyCode::Char('h'), modifiers: KeyModifiers::NONE }`
    /// - `KeyMsg { key: KeyCode::Char('e'), modifiers: KeyModifiers::NONE }`
    /// - `KeyMsg { key: KeyCode::Char('l'), modifiers: KeyModifiers::NONE }`
    /// - `KeyMsg { key: KeyCode::Char('l'), modifiers: KeyModifiers::NONE }`
    /// - `KeyMsg { key: KeyCode::Char('o'), modifiers: KeyModifiers::NONE }`
    /// - `KeyMsg { key: KeyCode::Enter, modifiers: KeyModifiers::NONE }`
    async fn run_custom_input(
        event_tx: crate::event::EventSender,
        reader: Pin<Box<dyn AsyncRead + Send + Unpin>>,
    ) -> Result<(), Error> {
        let mut reader = reader;
        let mut chunk = [0; 4096];
        let mut bytes = Vec::new();
        let mut after_cr = false;

        loop {
            let count = reader.read(&mut chunk).await.map_err(Error::Io)?;
            bytes.extend_from_slice(&chunk[..count]);

            for ch in take_text(&mut bytes, count == 0).chars() {
                // `\n`, `\r` and `\r\n` each are one Enter. The `\n` of the last one
                // may arrive much later than its `\r`, so do not wait for it.
                let ends_crlf = ch == '\n' && after_cr;
                after_cr = ch == '\r';
                if ends_crlf {
                    continue;
                }
                let key = match ch {
                    '\r' | '\n' => KeyCode::Enter,
                    ch => KeyCode::Char(ch),
                };
                let modifiers = KeyModifiers::NONE;
                let msg = KeyMsg { key, modifiers };
                if event_tx.send_wait(Box::new(msg)).await.is_err() {
                    return Ok(());
                }
            }

            if count == 0 {
                break; // EOF
            }
        }

        Ok(())
    }
}

/// Removes the text at the start of `bytes`, with `U+FFFD` for invalid parts.
/// Leaves a character that is still incomplete, unless this is the `end`.
fn take_text(bytes: &mut Vec<u8>, end: bool) -> String {
    let mut text = String::new();
    let mut done = 0;
    for part in bytes.utf8_chunks() {
        text.push_str(part.valid());
        done += part.valid().len();
        let invalid = part.invalid();
        let is_last = done + invalid.len() == bytes.len();
        let incomplete =
            || std::str::from_utf8(invalid).is_err_and(|err| err.error_len().is_none());
        if invalid.is_empty() || (is_last && !end && incomplete()) {
            break;
        }
        text.push(char::REPLACEMENT_CHARACTER);
        done += invalid.len();
    }
    bytes.drain(..done);
    text
}
