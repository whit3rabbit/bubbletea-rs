//! This module defines the `Program` struct and its associated `ProgramBuilder`,
//! which are responsible for coordinating the entire `bubbletea-rs` application lifecycle.
//! The `Program` sets up the terminal, handles input, executes commands, and renders
//! the model's view.

use crate::event::{KillMsg, RequestWindowSizeMsg};
use crate::{
    Error, InputHandler, InputSource, Model, Msg, QuitMsg, Terminal, TerminalInterface,
    WindowSizeMsg,
};
use std::any::Any;
use std::collections::VecDeque;
use std::future::Future;
use std::marker::PhantomData;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::Instant;

/// Defines the different modes for mouse motion reporting.
#[derive(Debug, Clone, Copy)]
pub enum MouseMotion {
    /// No mouse motion events are reported.
    None,
    /// Mouse motion events are reported from cell to cell while a button is held.
    /// On Windows this is the same as `All`.
    Cell,
    /// All mouse motion events are reported, including hovering.
    All,
}

use crate::event::CancellationToken;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::AsyncWrite;
use tokio::sync::Mutex;
use tokio::task::JoinSet;

/// Turns a caught panic payload into the documented error.
fn program_panic(payload: Box<dyn Any + Send>) -> Error {
    let msg = if let Some(s) = payload.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "<unknown panic>".to_string()
    };
    Error::ProgramPanic(msg)
}

/// Runs user code, converting a panic into an error when `catch` is set.
fn guard<T>(catch: bool, f: impl FnOnce() -> T) -> Result<T, Error> {
    if catch {
        catch_unwind(AssertUnwindSafe(f)).map_err(program_panic)
    } else {
        Ok(f())
    }
}

/// Stops the process group, as Ctrl+Z does in a cooked terminal, and returns
/// once it has been resumed.
#[cfg(unix)]
async fn stop_until_continued() {
    use tokio::signal::unix::{signal, SignalKind};

    // Listen before stopping, or the SIGCONT could be missed.
    let Ok(mut resumed) = signal(SignalKind::from_raw(libc::SIGCONT)) else {
        return;
    };
    // The whole group (pid 0), not just this process: under a wrapper such as
    // `cargo run` the shell only takes over once the wrapper stops as well.
    // SAFETY: kill() takes no pointers and has no memory-safety preconditions.
    if unsafe { libc::kill(0, libc::SIGTSTP) } != 0 {
        return;
    }
    // The kernel ignores SIGTSTP for orphaned process groups (no shell to
    // resume them), so no SIGCONT would ever arrive. Give up instead of hanging.
    let _ = tokio::time::timeout(Duration::from_millis(500), resumed.recv()).await;
}

/// Result of racing two futures with [`select2`].
enum Either<A, B> {
    First(A),
    Second(B),
}

/// Biased two-future race without `tokio::select!` (avoids `tokio-macros`).
async fn select2<A, B>(
    a: impl std::future::Future<Output = A>,
    b: impl std::future::Future<Output = B>,
) -> Either<A, B> {
    use std::task::Poll;
    let mut a = std::pin::pin!(a);
    let mut b = std::pin::pin!(b);
    std::future::poll_fn(|cx| {
        if let Poll::Ready(v) = a.as_mut().poll(cx) {
            return Poll::Ready(Either::First(v));
        }
        if let Poll::Ready(v) = b.as_mut().poll(cx) {
            return Poll::Ready(Either::Second(v));
        }
        Poll::Pending
    })
    .await
}

/// Notifies `ProgramHandle::wait` callers whenever `run()` exits, including on
/// panic unwind or future cancellation.
struct NotifyOnDrop(tokio::sync::watch::Sender<bool>);

impl Drop for NotifyOnDrop {
    fn drop(&mut self) {
        self.0.send_replace(true);
    }
}

/// Resolves to the message for the next termination signal.
///
/// The event loop keeps one of these alive across iterations. Creating a new
/// listener per iteration would miss signals that arrive during `update`.
async fn shutdown_signal(enabled: bool) -> Msg {
    if enabled {
        // SIGTERM's default action kills the process without restoring the
        // terminal, so treat it as a quit request like Go's Bubble Tea does.
        #[cfg(unix)]
        if let Ok(mut term) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            match select2(term.recv(), tokio::signal::ctrl_c()).await {
                Either::First(_) => return Box::new(QuitMsg),
                Either::Second(Ok(())) => return Box::new(crate::InterruptMsg),
                Either::Second(Err(_)) => {
                    let _ = term.recv().await;
                    return Box::new(QuitMsg);
                }
            }
        }
        #[cfg(not(unix))]
        if tokio::signal::ctrl_c().await.is_ok() {
            return Box::new(crate::InterruptMsg);
        }
    }
    std::future::pending().await
}

/// How an attempt to draw a frame ended.
enum Draw {
    Done,
    /// The writer is stuck, and the external token was cancelled.
    Cancelled,
    /// The writer is stuck, and `Program::kill()` was called.
    Killed,
    /// The writer is stuck, and this signal arrived.
    Signal(Msg),
}

/// Waits for `frame` to be written, but not once the program is asked to stop. A
/// writer that is stuck, such as a dead connection, would block that forever.
async fn draw_unless_stopped(
    frame: impl std::future::Future<Output = Result<(), Error>>,
    external_cancel: &Option<CancellationToken>,
    kill_token: &CancellationToken,
    mut signal: std::pin::Pin<&mut impl std::future::Future<Output = Msg>>,
) -> Result<Draw, Error> {
    use std::task::Poll;
    // Enough for a writer that is merely slow to finish the frame.
    const GRACE: Duration = Duration::from_millis(500);
    let mut frame = std::pin::pin!(frame);
    let mut kill = std::pin::pin!(kill_token.cancelled());
    let mut grace = std::pin::pin!(async {
        cancelled(external_cancel).await;
        tokio::time::sleep(GRACE).await;
    });
    std::future::poll_fn(|cx| {
        if let Poll::Ready(drawn) = frame.as_mut().poll(cx) {
            return Poll::Ready(drawn.map(|()| Draw::Done));
        }
        if kill.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Ok(Draw::Killed));
        }
        if grace.as_mut().poll(cx).is_ready() {
            return Poll::Ready(Ok(Draw::Cancelled));
        }
        if let Poll::Ready(msg) = signal.as_mut().poll(cx) {
            return Poll::Ready(Ok(Draw::Signal(msg)));
        }
        Poll::Pending
    })
    .await
}

/// Resolves when the token is cancelled. Never without a token.
async fn cancelled(token: &Option<CancellationToken>) {
    match token {
        Some(token) => token.cancelled().await,
        None => std::future::pending().await,
    }
}

/// Decrements `MemoryMonitor::active_tasks` when a task finishes or is aborted.
struct TaskCountGuard(Option<crate::memory::MemoryMonitor>);

impl Drop for TaskCountGuard {
    fn drop(&mut self) {
        if let Some(ref monitor) = self.0 {
            monitor.task_completed();
        }
    }
}

/// Queues `msg` for the event loop. Runs the commands of a batch or a sequence
/// first, and returns once they are done and their messages are queued.
fn deliver(
    msg: Msg,
    event_tx: crate::event::EventSender,
    monitor: Option<crate::memory::MemoryMonitor>,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
    use crate::event::{BatchCmdMsg, BatchMsgInternal, SequenceMsg};

    Box::pin(async move {
        let msg = match msg.downcast::<SequenceMsg>() {
            Ok(sequence) => {
                for cmd in sequence.0 {
                    if let Some(msg) = cmd.await {
                        deliver(msg, event_tx.clone(), monitor.clone()).await;
                    }
                }
                return;
            }
            Err(msg) => msg,
        };
        let msg = match msg.downcast::<BatchMsgInternal>() {
            Ok(batch) => {
                for msg in batch.messages {
                    deliver(msg, event_tx.clone(), monitor.clone()).await;
                }
                return;
            }
            Err(msg) => msg,
        };
        let msg = match msg.downcast::<BatchCmdMsg>() {
            Ok(batch) => {
                // Dropped, and so aborted, together with the sequence.
                let mut tasks = JoinSet::new();
                for cmd in batch.0 {
                    let event_tx = event_tx.clone();
                    let monitor = monitor.clone();
                    if let Some(ref m) = monitor {
                        m.task_spawned();
                    }
                    tasks.spawn(async move {
                        let _guard = TaskCountGuard(monitor.clone());
                        if let Some(msg) = cmd.await {
                            deliver(msg, event_tx, monitor).await;
                        }
                    });
                }
                while let Some(joined) = tasks.join_next().await {
                    match joined {
                        // Reported like a panic in any other command.
                        Err(err) if err.is_panic() => std::panic::resume_unwind(err.into_panic()),
                        _ => {}
                    }
                }
                return;
            }
            Err(msg) => msg,
        };
        let _ = event_tx.send_wait(msg).await;
    })
}

/// Alias for a model-aware message filter function used throughout Program.
///
/// This reduces repeated complex type signatures and improves readability.
type MessageFilter<M> = Box<dyn Fn(&M, Msg) -> Option<Msg> + Send>;

/// Configuration options for a `Program`.
///
/// This struct holds various settings that control the behavior of the `Program`,
/// such as terminal features, rendering options, and panic/signal handling.
pub struct ProgramConfig {
    /// Whether to use the alternate screen buffer.
    pub alt_screen: bool,
    /// The mouse motion reporting mode.
    pub mouse_motion: MouseMotion,
    /// Whether to report focus events.
    pub report_focus: bool,
    /// The target frames per second for rendering.
    pub fps: u32,
    /// Whether to disable the renderer entirely.
    pub without_renderer: bool,
    /// Whether to catch panics and convert them into `ProgramPanic` errors.
    pub catch_panics: bool,
    /// Whether to enable signal handling (e.g., Ctrl+C).
    pub signal_handler: bool,
    /// Whether to enable bracketed paste mode.
    pub bracketed_paste: bool,
    /// Optional custom output writer.
    pub output_writer: Option<Arc<Mutex<dyn AsyncWrite + Send + Unpin>>>,
    /// Optional cancellation token for external control.
    pub cancellation_token: Option<CancellationToken>,
    // Message filter is model-aware and stored on Program<M> instead of in ProgramConfig
    /// Optional custom input source.
    pub input_source: Option<InputSource>,
    /// The buffer size for the event channel (None for unbounded, Some(size) for bounded).
    pub event_channel_buffer: Option<usize>,
    /// Whether to enable memory usage monitoring.
    pub memory_monitoring: bool,
    /// Optional environment variables to apply to external process commands.
    pub environment: Option<HashMap<String, String>>,
}

impl std::fmt::Debug for ProgramConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProgramConfig")
            .field("alt_screen", &self.alt_screen)
            .field("mouse_motion", &self.mouse_motion)
            .field("report_focus", &self.report_focus)
            .field("fps", &self.fps)
            .field("without_renderer", &self.without_renderer)
            .field("catch_panics", &self.catch_panics)
            .field("signal_handler", &self.signal_handler)
            .field("bracketed_paste", &self.bracketed_paste)
            .field("cancellation_token", &self.cancellation_token)
            .field("environment", &self.environment.as_ref().map(|m| m.len()))
            .finish()
    }
}

impl Default for ProgramConfig {
    /// Returns the default `ProgramConfig`.
    ///
    /// By default, the program does not use the alternate screen, has no mouse
    /// motion reporting, does not report focus, targets 60 FPS, enables rendering,
    /// catches panics, handles signals, and disables bracketed paste.
    fn default() -> Self {
        Self {
            alt_screen: false,
            mouse_motion: MouseMotion::None,
            report_focus: false,
            fps: 60,
            without_renderer: false,
            catch_panics: true,
            signal_handler: true,
            bracketed_paste: false,
            output_writer: None,
            cancellation_token: None,
            input_source: None,
            event_channel_buffer: Some(1000), // Default to bounded channel with 1000 message buffer
            memory_monitoring: false,         // Disabled by default
            environment: None,
        }
    }
}

/// A builder for creating and configuring `Program` instances.
///
/// The `ProgramBuilder` provides a fluent API for setting various configuration
/// options before building the final `Program`.
pub struct ProgramBuilder<M: Model> {
    config: ProgramConfig,
    _phantom: PhantomData<M>,
    /// Optional model-aware message filter
    message_filter: Option<MessageFilter<M>>,
    /// Optional pre-constructed initial model and startup command
    initial_model: Option<(M, Option<crate::Cmd>)>,
}

impl<M: Model> ProgramBuilder<M> {
    /// Creates a new `ProgramBuilder` with default configuration.
    ///
    /// This method is used internally by `Program::builder()` and should not
    /// be called directly. Use `Program::builder()` instead.
    ///
    /// # Returns
    ///
    /// A new `ProgramBuilder` instance with default settings.
    pub(crate) fn new() -> Self {
        Self {
            config: ProgramConfig::default(),
            _phantom: PhantomData,
            message_filter: None,
            initial_model: None,
        }
    }

    /// Uses a pre-constructed model instance instead of calling [`Model::init`].
    ///
    /// Useful when your model needs runtime arguments (CLI flags, paths, channels)
    /// without storing them in global statics.
    pub fn with_model(mut self, model: M) -> Self {
        self.initial_model = Some((model, None));
        self
    }

    /// Uses a pre-constructed model instance and optional startup command instead
    /// of calling [`Model::init`].
    pub fn with_model_and_cmd(mut self, model: M, init_cmd: Option<crate::Cmd>) -> Self {
        self.initial_model = Some((model, init_cmd));
        self
    }

    /// Sets environment variables to apply to external process commands created
    /// via `command::exec_process`.
    ///
    /// These environment variables will be merged with the system environment
    /// when spawning external processes through commands.
    ///
    /// # Arguments
    ///
    /// * `env` - A `HashMap` of environment variable key-value pairs.
    ///
    /// # Example
    ///
    /// ```rust
    /// use std::collections::HashMap;
    /// use bubbletea_rs::Program;
    /// # use bubbletea_rs::Model;
    /// # struct MyModel;
    /// # impl Model for MyModel {
    /// #     fn init() -> (Self, Option<bubbletea_rs::Cmd>) { (MyModel, None) }
    /// #     fn update(&mut self, _: bubbletea_rs::Msg) -> Option<bubbletea_rs::Cmd> { None }
    /// #     fn view(&self) -> String { String::new() }
    /// # }
    ///
    /// let mut env = HashMap::new();
    /// env.insert("CUSTOM_VAR".to_string(), "value".to_string());
    ///
    /// let program = Program::<MyModel>::builder()
    ///     .with_environment(env)
    ///     .build();
    /// ```
    pub fn with_environment(mut self, env: HashMap<String, String>) -> Self {
        self.config.environment = Some(env);
        self
    }

    /// Sets whether to use the alternate screen buffer.
    ///
    /// When enabled, the application will run in an alternate screen buffer,
    /// preserving the main terminal content.
    pub fn alt_screen(mut self, enabled: bool) -> Self {
        self.config.alt_screen = enabled;
        self
    }

    /// Sets the mouse motion reporting mode.
    ///
    /// # Arguments
    ///
    /// * `motion` - The desired `MouseMotion` mode.
    pub fn mouse_motion(mut self, motion: MouseMotion) -> Self {
        self.config.mouse_motion = motion;
        self
    }

    /// Sets whether to report focus events.
    ///
    /// When enabled, the application will receive `FocusMsg` and `BlurMsg`
    /// when the terminal gains or loses focus.
    pub fn report_focus(mut self, enabled: bool) -> Self {
        self.config.report_focus = enabled;
        self
    }

    /// Sets the target frames per second for rendering.
    ///
    /// This controls how often the `view` method of the model is called and
    /// the terminal is updated.
    ///
    /// # Arguments
    ///
    /// * `fps` - The target frames per second.
    pub fn with_fps(mut self, fps: u32) -> Self {
        self.config.fps = fps;
        self
    }

    /// Disables the renderer.
    ///
    /// When disabled, the `view` method will not be called and no output
    /// will be rendered to the terminal. This is useful for testing or
    /// headless operations.
    pub fn without_renderer(mut self) -> Self {
        self.config.without_renderer = true;
        self
    }

    /// Sets whether to catch panics.
    ///
    /// When enabled, application panics will be caught and converted into
    /// `ProgramPanic` errors, allowing for graceful shutdown.
    pub fn catch_panics(mut self, enabled: bool) -> Self {
        self.config.catch_panics = enabled;
        self
    }

    /// Sets whether to enable signal handling.
    ///
    /// When enabled, the `Program` will listen for OS signals (e.g., Ctrl+C)
    /// and attempt a graceful shutdown.
    pub fn signal_handler(mut self, enabled: bool) -> Self {
        self.config.signal_handler = enabled;
        self
    }

    /// Sets whether to enable bracketed paste mode.
    ///
    /// When enabled, pasted text will be wrapped in special escape sequences,
    /// allowing the application to distinguish pasted input from typed input.
    pub fn bracketed_paste(mut self, enabled: bool) -> Self {
        self.config.bracketed_paste = enabled;
        self
    }

    /// Configures the program to use the default terminal input (stdin).
    ///
    /// This is the default behavior, so calling this method is optional.
    /// It's provided for explicit configuration when needed.
    ///
    /// # Returns
    ///
    /// The `ProgramBuilder` instance for method chaining.
    pub fn input_tty(self) -> Self {
        // No-op for now, as stdin is used by default
        self
    }

    /// Sets a custom input reader for the program.
    ///
    /// # Arguments
    ///
    /// * `reader` - A custom input stream that implements `tokio::io::AsyncRead + Send + Unpin`.
    pub fn input(mut self, reader: impl tokio::io::AsyncRead + Send + Unpin + 'static) -> Self {
        self.config.input_source = Some(InputSource::Custom(Box::pin(reader)));
        self
    }

    /// Sets a custom output writer for the program.
    ///
    /// # Arguments
    ///
    /// * `writer` - A custom output stream that implements `tokio::io::AsyncWrite + Send + Unpin`.
    pub fn output(mut self, writer: impl AsyncWrite + Send + Unpin + 'static) -> Self {
        self.config.output_writer = Some(Arc::new(Mutex::new(Box::new(writer))));
        self
    }

    /// Sets an external cancellation token for the program.
    ///
    /// When the token is cancelled, the program's event loop will gracefully shut down.
    ///
    /// # Arguments
    ///
    /// * `token` - The `CancellationToken` to use for external cancellation.
    pub fn context(mut self, token: CancellationToken) -> Self {
        self.config.cancellation_token = Some(token);
        self
    }

    /// Sets a model-aware message filter function.
    ///
    /// The provided closure will be called for each incoming message with access
    /// to the current model, allowing for context-aware transformation or filtering.
    ///
    /// # Arguments
    ///
    /// * `f` - A closure that takes `&M` and `Msg`, returning an `Option<Msg>`.
    pub fn filter(mut self, f: impl Fn(&M, Msg) -> Option<Msg> + Send + 'static) -> Self {
        self.message_filter = Some(Box::new(f));
        self
    }

    /// Sets the event channel buffer size.
    ///
    /// By default, the channel has a buffer of 1000 messages. Setting this to `None`
    /// will use an unbounded channel (not recommended for production), while setting
    /// it to `Some(size)` will use a bounded channel with the specified buffer size.
    ///
    /// # Arguments
    ///
    /// * `buffer_size` - The buffer size for the event channel.
    pub fn event_channel_buffer(mut self, buffer_size: Option<usize>) -> Self {
        self.config.event_channel_buffer = buffer_size;
        self
    }

    /// Enables memory usage monitoring.
    ///
    /// When enabled, the program will track memory usage metrics that can be
    /// accessed for debugging and performance analysis.
    pub fn memory_monitoring(mut self, enabled: bool) -> Self {
        self.config.memory_monitoring = enabled;
        self
    }

    /// Builds the `Program` instance with the configured options.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `Program` instance or an `Error` if building fails.
    pub fn build(self) -> Result<Program<M>, Error> {
        Program::new(self.config, self.message_filter, self.initial_model)
    }
}

/// A clonable handle for controlling and observing a running [`Program`].
///
/// Obtain a handle via [`Program::handle`] before calling [`Program::run`].
#[derive(Clone)]
pub struct ProgramHandle {
    event_tx: crate::event::EventSender,
    kill_token: CancellationToken,
    quit_token: CancellationToken,
    done_rx: tokio::sync::watch::Receiver<bool>,
    memory_monitor: Option<crate::memory::MemoryMonitor>,
}

impl ProgramHandle {
    /// Sends a raw [`Msg`] to the program's event loop.
    pub fn send(&self, msg: Msg) -> Result<(), Error> {
        self.event_tx.send(msg)
    }

    /// Sends any typed message to the program's event loop.
    pub fn send_msg<T: Any + Send + 'static>(&self, msg: T) -> Result<(), Error> {
        self.event_tx.send(Box::new(msg))
    }

    /// Requests a graceful shutdown, falling back to an out-of-band signal if
    /// the bounded event channel is full.
    pub fn quit(&self) {
        if matches!(
            self.event_tx.send(Box::new(QuitMsg)),
            Err(Error::ChannelFull)
        ) {
            self.quit_token.cancel();
        }
    }

    /// Requests immediate termination via an out-of-band token so it cannot be
    /// dropped when the bounded event channel is full.
    pub fn kill(&self) {
        self.kill_token.cancel();
        let _ = self.event_tx.send(Box::new(KillMsg));
    }

    /// Returns `true` once [`Program::run`] has exited.
    pub fn is_finished(&self) -> bool {
        *self.done_rx.borrow()
    }

    /// Waits asynchronously until [`Program::run`] has exited.
    pub async fn wait(&self) {
        let mut rx = self.done_rx.clone();
        let _ = rx.wait_for(|&done| done).await;
    }

    /// Returns a reference to the [`MemoryMonitor`](crate::memory::MemoryMonitor), if enabled.
    pub fn memory_monitor(&self) -> Option<&crate::memory::MemoryMonitor> {
        self.memory_monitor.as_ref()
    }

    /// Returns the current [`MemoryHealth`](crate::memory::MemoryHealth), if monitoring is enabled.
    pub fn memory_health(&self) -> Option<crate::memory::MemoryHealth> {
        self.memory_monitor.as_ref().map(|m| m.check_health())
    }
}

/// The main `Program` struct that coordinates the application.
///
/// The `Program` is responsible for setting up the terminal, managing the
/// event loop, executing commands, and rendering the model's view.
pub struct Program<M: Model> {
    /// The configuration for this `Program` instance.
    pub config: ProgramConfig,
    event_tx: crate::event::EventSender,
    event_rx: crate::event::EventReceiver,
    terminal: Option<Box<dyn TerminalInterface + Send>>,
    /// Active timer handles for cancellation
    active_timers: HashMap<u64, CancellationToken>,
    /// Set of spawned tasks that can be cancelled on shutdown
    task_set: JoinSet<Result<(), Error>>,
    /// Cancellation token for coordinated shutdown
    shutdown_token: CancellationToken,
    /// Out-of-band token triggered by `kill()` so it cannot be dropped when the
    /// bounded event channel is full.
    kill_token: CancellationToken,
    /// Out-of-band fallback token triggered by `quit()` if the bounded event
    /// channel is full.
    quit_token: CancellationToken,
    /// Signals completion to any cloned [`ProgramHandle`] waiters.
    done_tx: tokio::sync::watch::Sender<bool>,
    /// Memory usage monitor (optional)
    memory_monitor: Option<crate::memory::MemoryMonitor>,
    /// Optional model-aware message filter
    message_filter: Option<MessageFilter<M>>,
    /// Optional pre-constructed model and startup command
    initial_model: Option<(M, Option<crate::Cmd>)>,
    /// Whether the model asked for a visible cursor, so resuming keeps it.
    cursor_visible: bool,
    _phantom: PhantomData<M>,
}

impl<M: Model> Program<M> {
    /// Creates a new `ProgramBuilder` for configuring and building a `Program`.
    pub fn builder() -> ProgramBuilder<M> {
        ProgramBuilder::new()
    }

    /// Creates a new `ProgramBuilder` pre-configured with an initial model instance.
    pub fn with_model(model: M) -> ProgramBuilder<M> {
        ProgramBuilder::new().with_model(model)
    }

    /// Creates a new `Program` instance with the given configuration.
    ///
    /// This method is called internally by `ProgramBuilder::build()` and should not
    /// be called directly. Use `Program::builder()` followed by `build()` instead.
    ///
    /// # Arguments
    ///
    /// * `config` - The `ProgramConfig` to use for this program.
    /// * `message_filter` - Optional model-aware message filter function.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `Program` instance or an `Error` if initialization fails.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if:
    /// - Terminal initialization fails
    /// - Event channel setup fails
    /// - Global state initialization fails
    fn new(
        config: ProgramConfig,
        message_filter: Option<MessageFilter<M>>,
        initial_model: Option<(M, Option<crate::Cmd>)>,
    ) -> Result<Self, Error> {
        let (event_tx, event_rx) = if let Some(buffer_size) = config.event_channel_buffer {
            if buffer_size == 0 {
                return Err(Error::Configuration(
                    "event_channel_buffer must be greater than 0".to_string(),
                ));
            }
            let (tx, rx) = mpsc::channel(buffer_size);
            (
                crate::event::EventSender::Bounded(tx),
                crate::event::EventReceiver::Bounded(rx),
            )
        } else {
            let (tx, rx) = mpsc::unbounded_channel();
            (
                crate::event::EventSender::Unbounded(tx),
                crate::event::EventReceiver::Unbounded(rx),
            )
        };

        let terminal = if config.without_renderer {
            None
        } else {
            let output_writer_for_terminal = config.output_writer.clone();
            Some(Box::new(Terminal::new(output_writer_for_terminal)?)
                as Box<dyn TerminalInterface + Send>)
        };

        // Expose the event sender globally for command helpers
        let _ = crate::event::EVENT_SENDER.set(event_tx.clone());

        // Update the active command environment so subsequent programs override earlier ones.
        *crate::command::ACTIVE_COMMAND_ENV
            .write()
            .unwrap_or_else(|e| e.into_inner()) = config.environment.clone();
        // Keep the legacy OnceLock populated for backwards compatibility.
        let _ = crate::command::COMMAND_ENV.set(config.environment.clone().unwrap_or_default());

        let memory_monitor = if config.memory_monitoring {
            Some(crate::memory::MemoryMonitor::new())
        } else {
            None
        };

        let (done_tx, _) = tokio::sync::watch::channel(false);

        Ok(Self {
            config,
            event_tx,
            event_rx,
            terminal,
            active_timers: HashMap::new(),
            task_set: JoinSet::new(),
            shutdown_token: CancellationToken::new(),
            kill_token: CancellationToken::new(),
            quit_token: CancellationToken::new(),
            done_tx,
            memory_monitor,
            message_filter,
            initial_model,
            cursor_visible: false,
            _phantom: PhantomData,
        })
    }

    /// Runs the `bubbletea-rs` application.
    ///
    /// This method initializes the terminal, starts the event loop, and manages
    /// the application's lifecycle. It will continue to run until a `QuitMsg`
    /// is received or an unrecoverable error occurs.
    ///
    /// # Returns
    ///
    /// A `Result` containing the final `Model` state or an `Error` if the program
    /// terminates abnormally.
    pub async fn run(mut self) -> Result<M, Error> {
        let _done_guard = NotifyOnDrop(self.done_tx.clone());

        // Setup terminal
        if let Some(terminal) = &mut self.terminal {
            terminal.enter_raw_mode()?;
            if self.config.alt_screen {
                terminal.enter_alt_screen()?;
            }
            match self.config.mouse_motion {
                MouseMotion::Cell => terminal.enable_mouse_cell_motion()?,
                MouseMotion::All => terminal.enable_mouse_all_motion()?,
                MouseMotion::None => (),
            }
            if self.config.report_focus {
                terminal.enable_focus_reporting()?;
            }
            if self.config.bracketed_paste {
                terminal.enable_bracketed_paste()?;
            }
            terminal.hide_cursor()?;
        }

        let catch = self.config.catch_panics;
        let (mut model, mut cmd) = match self.initial_model.take() {
            Some(pair) => pair,
            None => guard(catch, M::init)?,
        };

        // Setup input handling - either terminal input or custom input source
        if self.terminal.is_some() || self.config.input_source.is_some() {
            let input_source = self.config.input_source.take();
            let input_handler = if let Some(source) = input_source {
                InputHandler::with_source(self.event_tx.clone(), source)
            } else {
                InputHandler::new(self.event_tx.clone())
            };
            let shutdown_token = self.shutdown_token.clone();

            // Update memory monitoring
            if let Some(ref monitor) = self.memory_monitor {
                monitor.task_spawned();
            }

            self.task_set.spawn(async move {
                match select2(shutdown_token.cancelled(), input_handler.run()).await {
                    Either::First(()) => Ok(()),
                    // A read error ends the program: without input the user
                    // would have no way to quit.
                    Either::Second(result) => result,
                }
            });
        }

        let signal_handler = self.config.signal_handler;
        let mut signal = std::pin::pin!(shutdown_signal(signal_handler));
        let external_cancel = self.config.cancellation_token.clone();
        let kill_token = self.kill_token.clone();
        let quit_token = self.quit_token.clone();
        let mut quit_token_dispatched = false;

        // Same limits as Go: 60 by default, at most 120.
        let fps = match self.config.fps {
            0 => 60,
            fps => fps.min(120),
        };
        let frame = Duration::from_secs(1) / fps;
        let mut next_frame = Instant::now();
        // Starts dirty so the first view shows without waiting for a message.
        let mut dirty = true;
        let mut last_view: Option<String> = None;
        // Whether the last frame was given up because the writer is stuck.
        let mut stuck = false;

        // Messages produced by the loop itself. They bypass the channel, which
        // may be full, and run before anything queued there.
        let mut pending: VecDeque<Msg> = VecDeque::new();
        // Like Go, tell the model the size before the first frame. A custom
        // writer has no size we could know.
        if self.config.output_writer.is_none() {
            pending.push_back(Box::new(RequestWindowSizeMsg));
        }

        let mut frame_sleep = std::pin::pin!(tokio::time::sleep_until(next_frame));
        let mut frame_sleep_deadline = next_frame;
        let mut kill_fut = std::pin::pin!(kill_token.cancelled());
        let mut ext_fut = std::pin::pin!(cancelled(&external_cancel));
        let mut quit_fut = std::pin::pin!(quit_token.cancelled());
        let mut last_rss_sample = Instant::now();
        let mut rss_sample_counter: u32 = 0;

        if let Some(ref monitor) = self.memory_monitor {
            if let Some(rss) = crate::memory::current_process_rss_bytes() {
                monitor.update_peak_memory(rss);
            }
        }

        let mut result = loop {
            if kill_token.is_cancelled() {
                break Err(Error::ProgramKilled);
            }

            if let Some(c) = cmd.take() {
                if let Err(err) = self.dispatch_cmd(c) {
                    break Err(err);
                }
            }

            // Release finished tasks. A JoinSet holds each one until it is joined.
            if let Err(err) = self.reap_tasks() {
                break Err(err);
            }

            if dirty && pending.is_empty() && Instant::now() >= next_frame {
                let drawing = self.render(&model, &mut last_view);
                match draw_unless_stopped(drawing, &external_cancel, &kill_token, signal.as_mut())
                    .await
                {
                    Ok(Draw::Done) => {
                        dirty = false;
                        stuck = false;
                        next_frame = Instant::now() + frame;
                    }
                    Ok(Draw::Cancelled) => {
                        stuck = true;
                        break Ok(());
                    }
                    Ok(Draw::Killed) => {
                        stuck = true;
                        break Err(Error::ProgramKilled);
                    }
                    Ok(Draw::Signal(msg)) => {
                        stuck = true;
                        signal.set(shutdown_signal(signal_handler));
                        pending.push_back(msg);
                    }
                    Err(err) => break Err(err),
                }
            }

            let mut msg = if let Some(msg) = pending.pop_front() {
                msg
            } else {
                use std::task::Poll;

                if dirty && next_frame != frame_sleep_deadline {
                    frame_sleep.as_mut().reset(next_frame);
                    frame_sleep_deadline = next_frame;
                }

                enum LoopEvent {
                    Killed,
                    Cancelled,
                    Quit,
                    Signal(Msg),
                    TaskFinished(Result<Result<(), Error>, tokio::task::JoinError>),
                    FrameDue,
                    Msg(Option<Msg>),
                }

                let event = std::future::poll_fn(|cx| {
                    if kill_fut.as_mut().poll(cx).is_ready() {
                        return Poll::Ready(LoopEvent::Killed);
                    }
                    if ext_fut.as_mut().poll(cx).is_ready() {
                        return Poll::Ready(LoopEvent::Cancelled);
                    }
                    if !quit_token_dispatched && quit_fut.as_mut().poll(cx).is_ready() {
                        return Poll::Ready(LoopEvent::Quit);
                    }
                    if let Poll::Ready(msg) = signal.as_mut().poll(cx) {
                        return Poll::Ready(LoopEvent::Signal(msg));
                    }
                    if let Poll::Ready(Some(joined)) = self.task_set.poll_join_next(cx) {
                        return Poll::Ready(LoopEvent::TaskFinished(joined));
                    }
                    if dirty && frame_sleep.as_mut().poll(cx).is_ready() {
                        return Poll::Ready(LoopEvent::FrameDue);
                    }
                    if let Poll::Ready(msg) = self.event_rx.poll_recv(cx) {
                        return Poll::Ready(LoopEvent::Msg(msg));
                    }
                    Poll::Pending
                })
                .await;

                match event {
                    LoopEvent::Killed => break Err(Error::ProgramKilled),
                    LoopEvent::Cancelled => break Ok(()),
                    LoopEvent::Quit => {
                        quit_token_dispatched = true;
                        Box::new(QuitMsg)
                    }
                    LoopEvent::Signal(msg) => {
                        signal.set(shutdown_signal(signal_handler));
                        msg
                    }
                    LoopEvent::TaskFinished(joined) => {
                        if let Err(err) = self.task_finished(joined) {
                            break Err(err);
                        }
                        continue;
                    }
                    LoopEvent::FrameDue => continue,
                    LoopEvent::Msg(Some(msg)) => msg,
                    LoopEvent::Msg(None) => break Err(Error::ChannelReceive),
                }
            };

            // KillMsg triggers immediate termination without touching the model
            if msg.is::<KillMsg>() {
                break Err(Error::ProgramKilled);
            }
            if let Some(filter_fn) = &self.message_filter {
                match guard(catch, || filter_fn(&model, msg)) {
                    Ok(Some(filtered_msg)) => msg = filtered_msg,
                    Ok(None) => continue, // Message was filtered out
                    Err(err) => break Err(err),
                }
                // If the filter produced a KillMsg, terminate immediately
                if msg.is::<KillMsg>() {
                    break Err(Error::ProgramKilled);
                }
            }

            // Messages the runtime consumes; the model never sees these.
            msg = match msg.downcast::<crate::event::EveryMsgInternal>() {
                Ok(every_msg) => {
                    self.spawn_timer(*every_msg);
                    continue;
                }
                Err(msg) => msg,
            };
            msg = match msg.downcast::<crate::event::BatchCmdMsg>() {
                Ok(batch) => {
                    // Dispatch all commands concurrently without waiting
                    let mut batch_err = None;
                    for c in batch.0 {
                        if let Err(err) = self.dispatch_cmd(c) {
                            batch_err = Some(err);
                            break;
                        }
                    }
                    if let Some(err) = batch_err {
                        break Err(err);
                    }
                    continue;
                }
                Err(msg) => msg,
            };
            if msg.is::<crate::event::SequenceMsg>() {
                let monitor = self.memory_monitor.clone();
                self.spawn_task(deliver(msg, self.event_tx.clone(), monitor));
                continue;
            }
            msg = match msg.downcast::<crate::event::BatchMsgInternal>() {
                Ok(batch) => {
                    // Requeue in order rather than calling update() directly, so
                    // runtime messages inside a sequence are handled too.
                    for item in batch.messages.into_iter().rev() {
                        pending.push_front(item);
                    }
                    continue;
                }
                Err(msg) => msg,
            };
            if msg.is::<crate::event::ClearScreenMsg>() {
                if let Some(terminal) = &mut self.terminal {
                    let _ = terminal.clear();
                }
                last_view = None;
                dirty = true;
                continue;
            }
            if msg.is::<crate::event::PrintMsg>() {
                if let Ok(print_msg) = msg.downcast::<crate::event::PrintMsg>() {
                    let _ = self.println(print_msg.0).await;
                    if last_view.as_deref().is_some_and(|v| !v.is_empty()) {
                        last_view = None;
                        dirty = true;
                    }
                }
                continue;
            }
            if msg.is::<crate::event::PrintfMsg>() {
                if let Ok(printf_msg) = msg.downcast::<crate::event::PrintfMsg>() {
                    let _ = self.printf(printf_msg.0).await;
                    if last_view.as_deref().is_some_and(|v| !v.is_empty()) {
                        last_view = None;
                        dirty = true;
                    }
                }
                continue;
            }
            if let Some(cancel_msg) = msg.downcast_ref::<crate::event::CancelTimerMsg>() {
                if let Some(token) = self.active_timers.remove(&cancel_msg.timer_id) {
                    token.cancel();
                    if let Some(ref monitor) = self.memory_monitor {
                        monitor.timer_removed();
                    }
                    if self.active_timers.capacity() > 64
                        && self.active_timers.len().saturating_mul(4)
                            < self.active_timers.capacity()
                    {
                        self.active_timers.shrink_to_fit();
                    }
                }
                continue;
            }
            if msg.is::<crate::event::CancelAllTimersMsg>() {
                for (_, token) in self.active_timers.drain() {
                    token.cancel();
                    if let Some(ref monitor) = self.memory_monitor {
                        monitor.timer_removed();
                    }
                }
                if self.active_timers.capacity() > 64 {
                    self.active_timers.shrink_to_fit();
                }
                continue;
            }
            if msg.is::<RequestWindowSizeMsg>() {
                if let Some((width, height)) = self
                    .terminal
                    .as_ref()
                    .and_then(|terminal| terminal.size().ok())
                    // Some pseudo-terminals never set a size and report zero.
                    .filter(|&(width, height)| width > 0 && height > 0)
                {
                    pending.push_front(Box::new(WindowSizeMsg { width, height }));
                }
                continue;
            }

            if msg.is::<crate::SuspendMsg>() {
                // Show the frame the model prepared for being suspended.
                if dirty {
                    let drawing = self.render(&model, &mut last_view);
                    match draw_unless_stopped(
                        drawing,
                        &external_cancel,
                        &kill_token,
                        signal.as_mut(),
                    )
                    .await
                    {
                        Ok(Draw::Done) => {}
                        Ok(Draw::Cancelled) => {
                            stuck = true;
                            break Ok(());
                        }
                        Ok(Draw::Killed) => {
                            stuck = true;
                            break Err(Error::ProgramKilled);
                        }
                        Ok(Draw::Signal(signal_msg)) => {
                            // Being stopped matters more than being suspended.
                            stuck = true;
                            signal.set(shutdown_signal(signal_handler));
                            pending.push_back(signal_msg);
                            continue;
                        }
                        Err(err) => break Err(err),
                    }
                }
                if let Err(err) = self.suspend().await {
                    break Err(err);
                }
                last_view = None;
                // The model sees SuspendMsg, then ResumeMsg, then the size: a
                // stopped process is not told about resizes.
                pending.push_front(Box::new(RequestWindowSizeMsg));
                pending.push_front(Box::new(crate::ResumeMsg));
            }

            // Messages that change the terminal and are also passed to the model.
            let (returned, invalidated) = self.apply_terminal_msg(msg);
            msg = returned;
            if invalidated || msg.is::<WindowSizeMsg>() {
                last_view = None; // The screen no longer matches the last frame
                if let Some(terminal) = &mut self.terminal {
                    terminal.invalidate();
                }
            }

            let is_quit = msg.is::<QuitMsg>();
            let is_interrupt = msg.is::<crate::InterruptMsg>();
            match guard(catch, || model.update(msg)) {
                Ok(next) => cmd = next,
                Err(err) => break Err(err),
            }
            dirty = true;
            if pending.is_empty() && pending.capacity() > 256 {
                pending.shrink_to(64);
            }
            if let Some(ref monitor) = self.memory_monitor {
                monitor.message_processed();
                monitor.set_channel_depth((self.event_rx.len() + pending.len()) as u64);
                rss_sample_counter = rss_sample_counter.wrapping_add(1);
                if rss_sample_counter.is_multiple_of(256)
                    || last_rss_sample.elapsed() >= Duration::from_secs(1)
                {
                    if let Some(rss) = crate::memory::current_process_rss_bytes() {
                        monitor.update_peak_memory(rss);
                    }
                    last_rss_sample = Instant::now();
                }
            }
            if is_quit {
                break Ok(());
            }
            if is_interrupt {
                break Err(Error::Interrupted);
            }
        };

        // A frame may still be waiting for its slot; show the final state.
        if result.is_ok() && dirty && !stuck {
            let drawing = self.render(&model, &mut last_view);
            result =
                match draw_unless_stopped(drawing, &external_cancel, &kill_token, signal.as_mut())
                    .await
                {
                    Ok(Draw::Killed) => Err(Error::ProgramKilled),
                    Ok(_) => Ok(()),
                    Err(err) => Err(err),
                };
        }

        // Restore terminal state on exit
        if let Some(terminal) = &mut self.terminal {
            let _ = terminal.show_cursor();
            let _ = terminal.disable_mouse();
            let _ = terminal.disable_focus_reporting();
            let _ = terminal.disable_bracketed_paste();
            // No-op unless active. A command may have entered it at runtime.
            let _ = terminal.exit_alt_screen();
            let _ = terminal.exit_raw_mode();
        }

        // Cleanup: cancel all tasks and wait for them to complete
        self.cleanup_tasks().await;

        result.map(|()| model)
    }

    /// Hands the terminal back to the shell and stops until resumed.
    ///
    /// Job control does not exist on Windows, so there this returns at once and
    /// the model gets its `ResumeMsg` immediately.
    async fn suspend(&mut self) -> Result<(), Error> {
        #[cfg(unix)]
        {
            self.release_terminal().await?;
            stop_until_continued().await;
            self.restore_terminal().await?;
        }
        Ok(())
    }

    /// Polls a command once synchronously so immediate commands avoid spawning a
    /// Tokio task. Pending commands (and messages that hit a full bounded queue)
    /// are handed off to a background task.
    fn dispatch_cmd(&mut self, mut cmd: crate::Cmd) -> Result<(), Error> {
        use std::task::{Context, Poll, Waker};

        let polled = guard(self.config.catch_panics, || {
            let mut cx = Context::from_waker(Waker::noop());
            cmd.as_mut().poll(&mut cx)
        })?;

        match polled {
            Poll::Pending => self.spawn_cmd(cmd),
            Poll::Ready(None) => {}
            Poll::Ready(Some(msg)) => match self.event_tx.try_send_or_return(msg) {
                Ok(()) | Err((Error::ChannelClosed, _)) => {}
                Err((_, msg)) => {
                    let event_tx = self.event_tx.clone();
                    self.spawn_task(async move {
                        let _ = event_tx.send_wait(msg).await;
                    });
                }
            },
        }
        Ok(())
    }

    /// Runs a command on its own task and queues the message it produces.
    fn spawn_cmd(&mut self, cmd: crate::Cmd) {
        let event_tx = self.event_tx.clone();
        self.spawn_task(async move {
            if let Some(msg) = cmd.await {
                let _ = event_tx.send_wait(msg).await;
            }
        });
    }

    /// Runs `task` until it is done or the program ends.
    fn spawn_task(&mut self, task: impl std::future::Future<Output = ()> + Send + 'static) {
        let shutdown_token = self.shutdown_token.clone();
        if let Some(ref monitor) = self.memory_monitor {
            monitor.task_spawned();
        }
        self.task_set.spawn(async move {
            // Includes sending messages: with a full queue that would block
            // shutdown, because nothing drains the queue by then.
            let _ = select2(shutdown_token.cancelled(), task).await;
            Ok(())
        });
    }

    /// Starts a repeating timer that runs until it is cancelled or the program ends.
    fn spawn_timer(&mut self, every: crate::event::EveryMsgInternal) {
        let crate::event::EveryMsgInternal {
            duration,
            func,
            cancellation_token,
            timer_id,
        } = every;
        let event_tx = self.event_tx.clone();

        // Cleanup cancels every token in this map, so no shutdown token is needed.
        self.active_timers
            .insert(timer_id, cancellation_token.clone());
        if let Some(ref monitor) = self.memory_monitor {
            monitor.timer_added();
            monitor.task_spawned();
        }

        self.task_set.spawn(async move {
            // `interval` panics on zero.
            let mut ticker = tokio::time::interval(duration.max(Duration::from_millis(1)));
            // After a stall, resume on schedule instead of firing a burst.
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            ticker.tick().await; // First tick completes immediately

            loop {
                match select2(cancellation_token.cancelled(), ticker.tick()).await {
                    Either::First(()) => break,
                    Either::Second(_) => {}
                }
                let msg = func(duration);
                match select2(cancellation_token.cancelled(), event_tx.send_wait(msg)).await {
                    Either::First(()) => break,
                    Either::Second(Err(_)) => break, // Receiver dropped
                    Either::Second(Ok(())) => {}
                }
            }
            Ok(())
        });
    }

    /// Joins every task that has already finished.
    fn reap_tasks(&mut self) -> Result<(), Error> {
        while let Some(joined) = self.task_set.try_join_next() {
            self.task_finished(joined)?;
        }
        Ok(())
    }

    /// Accounts for a finished task and surfaces its error or panic.
    fn task_finished(
        &self,
        joined: Result<Result<(), Error>, tokio::task::JoinError>,
    ) -> Result<(), Error> {
        if let Some(ref monitor) = self.memory_monitor {
            monitor.task_completed();
        }
        match joined {
            Ok(result) => result,
            Err(err) if err.is_panic() => {
                if self.config.catch_panics {
                    Err(program_panic(err.into_panic()))
                } else {
                    std::panic::resume_unwind(err.into_panic());
                }
            }
            Err(_) => Ok(()),
        }
    }

    /// Draws the model's view unless it matches what is already on screen.
    ///
    /// Not an `async fn` taking `&M`: holding that borrow across an await would
    /// make `run()` lose `Send` for every model that is not `Sync`.
    fn render<'a>(
        &'a mut self,
        model: &M,
        last_view: &'a mut Option<String>,
    ) -> impl std::future::Future<Output = Result<(), Error>> + Send + 'a {
        let view = self
            .terminal
            .is_some()
            .then(|| guard(self.config.catch_panics, || model.view()));
        let terminal = &mut self.terminal;
        async move {
            let (Some(terminal), Some(view)) = (terminal, view) else {
                return Ok(());
            };
            let view = view?;
            if view.is_empty() && last_view.as_deref().unwrap_or("").is_empty() {
                *last_view = Some(view);
                return Ok(());
            }
            if last_view.as_ref() != Some(&view) {
                terminal.render(&view).await?;
                *last_view = Some(view);
            }
            Ok(())
        }
    }

    /// Applies messages that control the terminal. Hands the message back, with
    /// whether the screen contents were invalidated.
    ///
    /// Also records each change, so that resuming from a suspend restores the
    /// current modes rather than the ones the program started with.
    fn apply_terminal_msg(&mut self, msg: Msg) -> (Msg, bool) {
        use crate::event::*;

        let Some(terminal) = &mut self.terminal else {
            return (msg, false);
        };
        if msg.is::<EnterAltScreenMsg>() {
            if terminal.enter_alt_screen().is_ok() {
                self.config.alt_screen = true;
                return (msg, true);
            }
        } else if msg.is::<ExitAltScreenMsg>() {
            if terminal.exit_alt_screen().is_ok() {
                self.config.alt_screen = false;
                return (msg, true);
            }
        } else if msg.is::<EnableMouseCellMotionMsg>() {
            if terminal.enable_mouse_cell_motion().is_ok() {
                self.config.mouse_motion = MouseMotion::Cell;
            }
        } else if msg.is::<EnableMouseAllMotionMsg>() {
            if terminal.enable_mouse_all_motion().is_ok() {
                self.config.mouse_motion = MouseMotion::All;
            }
        } else if msg.is::<DisableMouseMsg>() {
            if terminal.disable_mouse().is_ok() {
                self.config.mouse_motion = MouseMotion::None;
            }
        } else if msg.is::<EnableReportFocusMsg>() {
            if terminal.enable_focus_reporting().is_ok() {
                self.config.report_focus = true;
            }
        } else if msg.is::<DisableReportFocusMsg>() {
            if terminal.disable_focus_reporting().is_ok() {
                self.config.report_focus = false;
            }
        } else if msg.is::<EnableBracketedPasteMsg>() {
            if terminal.enable_bracketed_paste().is_ok() {
                self.config.bracketed_paste = true;
            }
        } else if msg.is::<DisableBracketedPasteMsg>() {
            if terminal.disable_bracketed_paste().is_ok() {
                self.config.bracketed_paste = false;
            }
        } else if msg.is::<ShowCursorMsg>() {
            if terminal.show_cursor().is_ok() {
                self.cursor_visible = true;
            }
        } else if msg.is::<HideCursorMsg>() {
            if terminal.hide_cursor().is_ok() {
                self.cursor_visible = false;
            }
        } else if msg.is::<SetWindowTitleMsg>() {
            let title = msg.downcast_ref::<SetWindowTitleMsg>().map(|m| m.0.clone());
            let _ = terminal.set_window_title(&title.unwrap_or_default());
        }
        (msg, false)
    }

    /// Clean up all spawned tasks on program shutdown.
    ///
    /// This method is called internally during program shutdown to ensure
    /// all background tasks are properly terminated. It:
    /// 1. Cancels the shutdown token to signal all tasks to stop
    /// 2. Cancels all active timers
    /// 3. Waits for tasks to complete with a timeout
    /// 4. Aborts any remaining unresponsive tasks
    ///
    /// This prevents resource leaks and ensures clean program termination.
    async fn cleanup_tasks(&mut self) {
        // Cancel the shutdown token to signal all tasks to stop
        self.shutdown_token.cancel();

        // Cancel all active timers
        for (_, token) in self.active_timers.drain() {
            token.cancel();
            if let Some(ref monitor) = self.memory_monitor {
                monitor.timer_removed();
            }
        }

        // Wait for all tasks to complete, with a timeout to avoid hanging
        let timeout = std::time::Duration::from_millis(500);
        let _ = tokio::time::timeout(timeout, async {
            while (self.task_set.join_next().await).is_some() {
                if let Some(ref monitor) = self.memory_monitor {
                    monitor.task_completed();
                }
            }
        })
        .await;

        // Abort any remaining tasks that didn't respond to cancellation
        let remaining = self.task_set.len();
        self.task_set.abort_all();
        if let Some(ref monitor) = self.memory_monitor {
            for _ in 0..remaining {
                monitor.task_completed();
            }
            monitor.set_channel_depth(0);
        }
    }

    /// Returns a clonable [`ProgramHandle`] for sending messages, quitting,
    /// killing, or waiting for the program after [`Program::run`] starts.
    pub fn handle(&self) -> ProgramHandle {
        ProgramHandle {
            event_tx: self.event_tx.clone(),
            kill_token: self.kill_token.clone(),
            quit_token: self.quit_token.clone(),
            done_rx: self.done_tx.subscribe(),
            memory_monitor: self.memory_monitor.clone(),
        }
    }

    /// Sends any typed message to the `Program`'s event loop.
    pub fn send_msg<T: Any + Send + 'static>(&self, msg: T) -> Result<(), Error> {
        self.event_tx.send(Box::new(msg))
    }

    /// Returns a sender that can be used to send messages to the `Program`'s event loop.
    ///
    /// This is useful for sending messages from outside the `Model`'s `update` method,
    /// for example, from asynchronous tasks or other threads.
    ///
    /// # Returns
    ///
    /// An `EventSender` that can be used to send messages.
    pub fn sender(&self) -> crate::event::EventSender {
        self.event_tx.clone()
    }

    /// Sends a message to the `Program`'s event loop.
    ///
    /// This is a convenience method that wraps the `sender()` method.
    /// The message will be processed by the model's `update` method.
    ///
    /// # Arguments
    ///
    /// * `msg` - The `Msg` to send to the event loop.
    ///
    /// # Returns
    ///
    /// A `Result` indicating success or a channel-related error if the message could not be sent.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if:
    /// - The event channel is full (for bounded channels)
    /// - The receiver has been dropped
    ///
    /// # Example
    ///
    /// ```rust
    /// # use bubbletea_rs::{Program, Model, KeyMsg};
    /// # struct MyModel;
    /// # impl Model for MyModel {
    /// #     fn init() -> (Self, Option<bubbletea_rs::Cmd>) { (MyModel, None) }
    /// #     fn update(&mut self, _: bubbletea_rs::Msg) -> Option<bubbletea_rs::Cmd> { None }
    /// #     fn view(&self) -> String { String::new() }
    /// # }
    /// # async fn example() -> Result<(), bubbletea_rs::Error> {
    /// let program = Program::<MyModel>::builder().build()?;
    /// let key_msg = KeyMsg {
    ///     key: bubbletea_rs::KeyCode::Enter,
    ///     modifiers: bubbletea_rs::KeyModifiers::empty(),
    /// };
    /// program.send(Box::new(key_msg))?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn send(&self, msg: Msg) -> Result<(), Error> {
        self.event_tx.send(msg)
    }

    /// Sends a `QuitMsg` to the `Program`'s event loop, initiating a graceful shutdown.
    ///
    /// This causes the event loop to terminate gracefully after processing any
    /// remaining messages in the queue. The terminal state will be properly restored.
    ///
    /// # Example
    ///
    /// ```rust
    /// # use bubbletea_rs::{Program, Model};
    /// # struct MyModel;
    /// # impl Model for MyModel {
    /// #     fn init() -> (Self, Option<bubbletea_rs::Cmd>) { (MyModel, None) }
    /// #     fn update(&mut self, _: bubbletea_rs::Msg) -> Option<bubbletea_rs::Cmd> { None }
    /// #     fn view(&self) -> String { String::new() }
    /// # }
    /// # async fn example() -> Result<(), bubbletea_rs::Error> {
    /// let program = Program::<MyModel>::builder().build()?;
    /// program.quit(); // Gracefully shutdown the program
    /// # Ok(())
    /// # }
    /// ```
    pub fn quit(&self) {
        if matches!(
            self.event_tx.send(Box::new(QuitMsg)),
            Err(Error::ChannelFull)
        ) {
            self.quit_token.cancel();
        }
    }

    /// Get a reference to the memory monitor, if enabled.
    ///
    /// Returns `None` if memory monitoring is disabled.
    pub fn memory_monitor(&self) -> Option<&crate::memory::MemoryMonitor> {
        self.memory_monitor.as_ref()
    }

    /// Get memory usage health information, if monitoring is enabled.
    ///
    /// Returns `None` if memory monitoring is disabled.
    pub fn memory_health(&self) -> Option<crate::memory::MemoryHealth> {
        self.memory_monitor.as_ref().map(|m| m.check_health())
    }

    /// Sends a `KillMsg` to the `Program`'s event loop, initiating an immediate termination.
    ///
    /// Unlike `quit()`, which performs a graceful shutdown, `kill()` causes the event loop
    /// to stop as soon as possible and returns `Error::ProgramKilled`.
    pub fn kill(&self) {
        self.kill_token.cancel();
        let _ = self.event_tx.send(Box::new(KillMsg));
    }

    /// Waits for the `Program` to finish execution.
    ///
    /// This method blocks until the program's event loop has exited.
    ///
    /// # Note
    ///
    /// This is currently a no-op since the `Program` is consumed by `run()`.
    /// In a real implementation, you'd need to track the program's state separately,
    /// similar to how Go's context.Context works with goroutines.
    ///
    /// # Future Implementation
    ///
    /// A future version might track program state separately to enable proper
    /// waiting functionality without consuming the `Program` instance.
    pub async fn wait(&self) {
        // Since the Program is consumed by run(), we can't really wait for it.
        // This would need a different architecture to implement properly,
        // similar to how Go's context.Context works with goroutines.
        tokio::task::yield_now().await;
    }

    /// Releases control of the terminal.
    ///
    /// This method restores the terminal to its original state, disabling raw mode,
    /// exiting alternate screen, disabling mouse and focus reporting, and showing the cursor.
    pub async fn release_terminal(&mut self) -> Result<(), Error> {
        if let Some(terminal) = &mut self.terminal {
            let mut first_err: Option<Error> = None;
            let mut record = |res: Result<(), Error>| {
                if let Err(err) = res {
                    if first_err.is_none() {
                        first_err = Some(err);
                    }
                }
            };
            record(terminal.show_cursor());
            record(terminal.disable_mouse());
            record(terminal.disable_focus_reporting());
            record(terminal.disable_bracketed_paste());
            record(terminal.exit_alt_screen());
            record(terminal.exit_raw_mode());
            if let Some(err) = first_err {
                return Err(err);
            }
        }
        Ok(())
    }

    /// Restores control of the terminal.
    ///
    /// This method re-initializes the terminal based on the `ProgramConfig`,
    /// enabling raw mode, entering alternate screen, enabling mouse and focus reporting,
    /// and hiding the cursor.
    pub async fn restore_terminal(&mut self) -> Result<(), Error> {
        if let Some(terminal) = &mut self.terminal {
            terminal.enter_raw_mode()?;
            if self.config.alt_screen {
                terminal.enter_alt_screen()?;
            }
            match self.config.mouse_motion {
                MouseMotion::Cell => terminal.enable_mouse_cell_motion()?,
                MouseMotion::All => terminal.enable_mouse_all_motion()?,
                MouseMotion::None => (),
            }
            if self.config.report_focus {
                terminal.enable_focus_reporting()?;
            }
            if self.config.bracketed_paste {
                terminal.enable_bracketed_paste()?;
            }
            if !self.cursor_visible {
                terminal.hide_cursor()?;
            }
        }
        Ok(())
    }

    /// Prints a line to the terminal without going through the renderer.
    ///
    /// This is useful for debugging or for outputting messages that shouldn't
    /// be part of the managed UI. The output bypasses the normal rendering
    /// pipeline and goes directly to stdout.
    ///
    /// # Arguments
    ///
    /// * `s` - The string to print, a newline will be automatically added.
    ///
    /// # Returns
    ///
    /// A `Result` indicating success or an IO error if printing fails.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if stdout flushing fails.
    ///
    /// # Warning
    ///
    /// Using this method while the program is running may interfere with
    /// the normal UI rendering. It's recommended to use this only for
    /// debugging purposes or when the renderer is disabled.
    pub async fn println(&mut self, s: String) -> Result<(), Error> {
        if let Some(terminal) = &mut self.terminal {
            terminal.print_line(&s).await
        } else if let Some(writer) = &self.config.output_writer {
            use tokio::io::AsyncWriteExt;
            let mut writer = writer.lock().await;
            writer.write_all(s.as_bytes()).await?;
            writer.write_all(b"\n").await?;
            writer.flush().await?;
            Ok(())
        } else {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            writeln!(out, "{s}")?;
            out.flush()?;
            Ok(())
        }
    }

    /// Prints formatted text to the terminal without going through the renderer.
    ///
    /// This is useful for debugging or for outputting messages that shouldn't
    /// be part of the managed UI. The output bypasses the normal rendering
    /// pipeline and goes directly to stdout without adding a newline.
    ///
    /// # Arguments
    ///
    /// * `s` - The string to print without adding a newline.
    ///
    /// # Returns
    ///
    /// A `Result` indicating success or an IO error if printing fails.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if stdout flushing fails.
    ///
    /// # Warning
    ///
    /// Using this method while the program is running may interfere with
    /// the normal UI rendering. It's recommended to use this only for
    /// debugging purposes or when the renderer is disabled.
    pub async fn printf(&mut self, s: String) -> Result<(), Error> {
        if let Some(terminal) = &mut self.terminal {
            terminal.print_formatted(&s).await
        } else if let Some(writer) = &self.config.output_writer {
            use tokio::io::AsyncWriteExt;
            let mut writer = writer.lock().await;
            writer.write_all(s.as_bytes()).await?;
            writer.flush().await?;
            Ok(())
        } else {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            write!(out, "{s}")?;
            out.flush()?;
            Ok(())
        }
    }
}
