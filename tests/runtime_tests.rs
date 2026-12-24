//! End-to-end tests of the `Program` event loop. They run without a renderer so
//! they need no TTY.

use bubbletea_rs::event::{next_timer_id, KeyMsg};
use bubbletea_rs::{command, Cmd, Error, Model, Msg, Program, QuitMsg};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(5);

struct Tick;

/// Each test defines its own model, so the shared statics never cross tests.
macro_rules! model {
    ($name:ident, $init:expr, $update:expr) => {
        struct $name(#[allow(dead_code)] usize);
        impl Model for $name {
            fn init() -> (Self, Option<Cmd>) {
                (Self(0), $init)
            }
            fn update(&mut self, msg: Msg) -> Option<Cmd> {
                #[allow(clippy::redundant_closure_call)]
                ($update)(self, msg)
            }
            fn view(&self) -> String {
                String::new()
            }
        }
    };
}

// A burst larger than the channel must not kill the input reader or lose keys.
static KEYS: AtomicUsize = AtomicUsize::new(0);
model!(Paste, None, |_: &mut Paste, msg: Msg| {
    if let Some(k) = msg.downcast_ref::<KeyMsg>() {
        if k.key == crossterm::event::KeyCode::Enter {
            return Some(command::quit());
        }
        KEYS.fetch_add(1, Ordering::SeqCst);
    }
    None
});

#[tokio::test]
async fn input_burst_larger_than_channel_is_not_lost() {
    let text: &'static [u8] = Box::leak(format!("{}\n", "x".repeat(5000)).into_bytes().into());
    let program = Program::<Paste>::builder()
        .without_renderer()
        .signal_handler(false)
        .input(text)
        .build()
        .unwrap();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    assert_eq!(KEYS.load(Ordering::SeqCst), 5000);
    assert!(done.expect("program hung: input reader died").is_ok());
}

// Command results must survive a full queue. A lost QuitMsg hangs the app.
model!(
    Burst,
    Some(command::batch(
        (0..50)
            .map(|_| Box::pin(async { Some(Box::new(Tick) as Msg) }) as Cmd)
            .collect()
    )),
    |m: &mut Burst, msg: Msg| {
        if msg.is::<Tick>() {
            m.0 += 1;
        }
        (m.0 == 50).then(command::quit)
    }
);

#[tokio::test]
async fn command_results_survive_a_full_queue() {
    let program = Program::<Burst>::builder()
        .without_renderer()
        .signal_handler(false)
        .event_channel_buffer(Some(4))
        .build()
        .unwrap();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    assert_eq!(done.expect("command results were dropped").unwrap().0, 50);
}

// Internal messages inside a sequence have to reach the runtime.
model!(
    Seq,
    Some(command::sequence(vec![
        command::batch(vec![Box::pin(async { Some(Box::new(Tick) as Msg) })]),
        command::sequence(vec![Box::pin(async { Some(Box::new(Tick) as Msg) })]),
        command::every(Duration::from_millis(5), |_| Box::new(Tick) as Msg),
    ])),
    |m: &mut Seq, msg: Msg| {
        if msg.is::<Tick>() {
            m.0 += 1;
        }
        (m.0 == 5).then(command::quit)
    }
);

#[tokio::test]
async fn sequence_dispatches_nested_batch_sequence_and_every() {
    let program = Program::<Seq>::builder()
        .without_renderer()
        .signal_handler(false)
        .build()
        .unwrap();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    assert!(done.expect("nested commands never ran").is_ok());
}

// catch_panics documents that panics become Error::ProgramPanic.
model!(
    PanicUpdate,
    Some(Box::pin(async { Some(Box::new(Tick) as Msg) })),
    |_: &mut PanicUpdate, _: Msg| -> Option<Cmd> { panic!("boom-update") }
);

#[tokio::test]
async fn panic_in_update_becomes_program_panic() {
    let program = Program::<PanicUpdate>::builder()
        .without_renderer()
        .signal_handler(false)
        .build()
        .unwrap();
    // Spawned so an escaping panic shows up as a JoinError, not a test abort.
    let done = tokio::time::timeout(LIMIT, tokio::spawn(program.run())).await;
    match done.expect("hung").expect("panic escaped run()") {
        Err(Error::ProgramPanic(m)) => assert!(m.contains("boom-update"), "{m}"),
        other => panic!("expected ProgramPanic, got {:?}", other.err()),
    }
}

model!(
    PanicCmd,
    Some(Box::pin(async { panic!("boom-cmd") })),
    |_: &mut PanicCmd, _: Msg| -> Option<Cmd> { None }
);

#[tokio::test]
async fn panic_in_command_becomes_program_panic() {
    let program = Program::<PanicCmd>::builder()
        .without_renderer()
        .signal_handler(false)
        .build()
        .unwrap();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    match done.expect("a panicking command left the program hanging") {
        Err(Error::ProgramPanic(m)) => assert!(m.contains("boom-cmd"), "{m}"),
        other => panic!("expected ProgramPanic, got {:?}", other.err()),
    }
}

// Finished command tasks must be released while the program is still running.
static MONITOR: std::sync::OnceLock<bubbletea_rs::MemoryMonitor> = std::sync::OnceLock::new();
static PEAK: AtomicUsize = AtomicUsize::new(0);
fn step() -> Cmd {
    Box::pin(async { Some(Box::new(Tick) as Msg) })
}
model!(Reap, Some(step()), |m: &mut Reap, _: Msg| {
    m.0 += 1;
    let live = MONITOR.get().unwrap().get_active_tasks() as usize;
    PEAK.fetch_max(live, Ordering::SeqCst);
    Some(if m.0 == 500 { command::quit() } else { step() })
});

#[tokio::test]
async fn finished_command_tasks_are_released() {
    let program = Program::<Reap>::builder()
        .without_renderer()
        .signal_handler(false)
        .memory_monitoring(true)
        .build()
        .unwrap();
    let _ = MONITOR.set(program.memory_monitor().unwrap().clone());
    tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();
    let peak = PEAK.load(Ordering::SeqCst);
    assert!(peak < 10, "{peak} finished tasks were still held");
}

#[tokio::test]
async fn zero_duration_tick_fires() {
    let cmd = command::tick(Duration::ZERO, |_| Box::new(QuitMsg) as Msg);
    let msg = tokio::spawn(cmd).await.expect("tick(0) panicked");
    assert!(msg.unwrap().is::<QuitMsg>());
    assert!(next_timer_id() > 0);
}

// `tokio::spawn(program.run())` has to compile for models that are not Sync.
struct NotSync(#[allow(dead_code)] std::cell::Cell<u8>);
impl Model for NotSync {
    fn init() -> (Self, Option<Cmd>) {
        (Self(Default::default()), None)
    }
    fn update(&mut self, _: Msg) -> Option<Cmd> {
        None
    }
    fn view(&self) -> String {
        String::new()
    }
}

#[test]
fn run_is_send_for_models_that_are_not_sync() {
    fn assert_send<T: Send>(_: T) {}
    let program = Program::<NotSync>::builder()
        .without_renderer()
        .build()
        .unwrap();
    assert_send(program.run());
}

// A shutdown must not wait for tasks blocked on a full queue. The token is
// cancelled from update(), when the other 199 tasks are already blocked.
static STOP: std::sync::OnceLock<bubbletea_rs::CancellationToken> = std::sync::OnceLock::new();
model!(
    Full,
    Some(command::batch(
        (0..200)
            .map(|_| Box::pin(async { Some(Box::new(Tick) as Msg) }) as Cmd)
            .collect()
    )),
    |_: &mut Full, _: Msg| -> Option<Cmd> {
        STOP.get().unwrap().cancel();
        None
    }
);

#[tokio::test]
async fn shutdown_is_prompt_with_a_full_queue() {
    let token = STOP.get_or_init(Default::default).clone();
    let program = Program::<Full>::builder()
        .without_renderer()
        .signal_handler(false)
        .event_channel_buffer(Some(1))
        .context(token)
        .build()
        .unwrap();
    let start = std::time::Instant::now();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    assert!(done.expect("hung").is_ok());
    // cleanup_tasks() gives stuck tasks 500ms before aborting them.
    assert!(start.elapsed() < Duration::from_millis(400));
}

// Leading spaces are keystrokes too.
static SPACES: AtomicUsize = AtomicUsize::new(0);
model!(Spaces, None, |_: &mut Spaces, msg: Msg| {
    match msg.downcast_ref::<KeyMsg>()?.key {
        crossterm::event::KeyCode::Char(' ') => {
            SPACES.fetch_add(1, Ordering::SeqCst);
            None
        }
        crossterm::event::KeyCode::Enter => Some(command::quit()),
        _ => None,
    }
});

#[tokio::test]
async fn custom_input_keeps_surrounding_spaces() {
    let program = Program::<Spaces>::builder()
        .without_renderer()
        .signal_handler(false)
        .input(&b"  hi \n"[..])
        .build()
        .unwrap();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    assert!(done.expect("hung").is_ok());
    assert_eq!(SPACES.load(Ordering::SeqCst), 3);
}

/// Counts writes so a frame split over several flushes is caught.
#[derive(Clone, Default)]
struct Recorder(std::sync::Arc<std::sync::Mutex<Vec<Vec<u8>>>>);
impl tokio::io::AsyncWrite for Recorder {
    fn poll_write(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        self.0.lock().unwrap().push(buf.to_vec());
        std::task::Poll::Ready(Ok(buf.len()))
    }
    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
    fn poll_shutdown(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
}

#[tokio::test]
async fn a_frame_is_one_write() {
    use bubbletea_rs::{Terminal, TerminalInterface};
    let rec = Recorder::default();
    let mut term = Terminal::new(Some(std::sync::Arc::new(tokio::sync::Mutex::new(
        rec.clone(),
    ))))
    .unwrap();
    term.render("a\nb\n").await.unwrap();
    let writes = rec.0.lock().unwrap().clone();
    assert_eq!(writes, vec![b"\x1b[H\x1b[2Ja\r\nb\r\n".to_vec()]);
}

// Terminals may save the screen to the scrollback on every full clear, so only
// the first frame may use one.
#[tokio::test]
async fn later_frames_are_drawn_in_place() {
    use bubbletea_rs::{Terminal, TerminalInterface};
    let rec = Recorder::default();
    let mut term = Terminal::new(Some(std::sync::Arc::new(tokio::sync::Mutex::new(
        rec.clone(),
    ))))
    .unwrap();
    for view in ["a\nb", "c", "d"] {
        term.render(view).await.unwrap();
    }
    let writes = rec.0.lock().unwrap().clone();
    let full_clear = |w: &Vec<u8>| w.windows(4).any(|w| w == b"\x1b[2J");
    assert!(full_clear(&writes[0]));
    assert_eq!(writes[1], b"\x1b[2;1H\x1b[J\x1b[1;1H\x1b[2Kc");
    assert_eq!(writes[2], b"\x1b[2;1H\x1b[J\x1b[1;1H\x1b[2Kd");
}

/// Reruns a test of this file as a child inside a pseudo-terminal of 53x17,
/// for tests of what happens with a real terminal. Returns all it printed.
#[cfg(unix)]
mod pty {
    use std::io::Read;
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::unix::process::CommandExt;

    const CHILD: &str = "BUBBLETEA_PTY_CHILD";

    pub fn is_child() -> bool {
        std::env::var_os(CHILD).is_some()
    }

    pub fn rerun(test: &str) -> String {
        let size = libc::winsize {
            ws_row: 17,
            ws_col: 53,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let (mut master, mut slave) = (0, 0);
        // SAFETY: the out-pointers are valid, and null means "defaults". Both
        // descriptors are fresh, so each has exactly one owner.
        let (master, slave) = unsafe {
            let ok = libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &size as *const _ as *mut _,
            );
            assert_eq!(ok, 0);
            (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave))
        };

        let mut cmd = std::process::Command::new(std::env::current_exe().unwrap());
        cmd.args(["--exact", test, "--nocapture"])
            .env(CHILD, "1")
            .stdin(slave.try_clone().unwrap())
            .stdout(slave);
        // SAFETY: both calls are async-signal-safe.
        unsafe {
            cmd.pre_exec(|| {
                // The pty must be the controlling terminal behind /dev/tty.
                libc::setsid();
                libc::ioctl(0, libc::TIOCSCTTY as _, 0);
                Ok(())
            });
        }
        let mut child = cmd.spawn().unwrap();
        drop(cmd); // Holds the slave open, which would keep the reader waiting

        // Drained so the child never blocks on a full pty.
        let reader = std::thread::spawn(move || {
            let mut output = Vec::new();
            // Ends with an error on Linux once the child is gone.
            let _ = std::fs::File::from(master).read_to_end(&mut output);
            String::from_utf8_lossy(&output).into_owned()
        });
        let status = child.wait().unwrap();
        let output = reader.join().unwrap();
        assert!(status.success(), "{output}");
        output
    }
}

// Go sends the size at startup. Without it, layouts keep their built-in default
// until the user happens to resize.
#[cfg(unix)]
mod startup_size {
    use super::*;
    use bubbletea_rs::WindowSizeMsg;

    struct Size(Vec<(u16, u16)>);
    impl Model for Size {
        fn init() -> (Self, Option<Cmd>) {
            // Quits late enough for an unwanted second message to show up.
            let quit = command::tick(Duration::from_millis(200), |_| Box::new(QuitMsg));
            (Self(Vec::new()), Some(quit))
        }
        fn update(&mut self, msg: Msg) -> Option<Cmd> {
            if let Some(size) = msg.downcast_ref::<WindowSizeMsg>() {
                self.0.push((size.width, size.height));
            }
            None
        }
        fn view(&self) -> String {
            String::new()
        }
    }

    #[tokio::test]
    async fn is_sent_once() {
        if !pty::is_child() {
            pty::rerun("startup_size::is_sent_once");
            return;
        }
        let program = Program::<Size>::builder().build().unwrap();
        let done = tokio::time::timeout(LIMIT, program.run()).await;
        assert_eq!(done.expect("hung").unwrap().0, [(53, 17)]);
    }
}

// Cell motion is movement with a button held. Reporting every movement costs an
// update and a view for each cell the pointer passes over.
#[cfg(unix)]
#[tokio::test]
async fn mouse_cell_motion_does_not_report_hovering() {
    use bubbletea_rs::{Terminal, TerminalInterface};
    if pty::is_child() {
        let mut term = <Terminal as TerminalInterface>::new(None).unwrap();
        term.enable_mouse_cell_motion().unwrap();
        println!("<all>");
        term.enable_mouse_all_motion().unwrap();
        println!("<cell>");
        term.enable_mouse_cell_motion().unwrap();
        println!("<off>");
        term.disable_mouse().unwrap();
        return;
    }
    let output = pty::rerun("mouse_cell_motion_does_not_report_hovering");
    let (cell, rest) = output.split_once("<all>").unwrap();
    let (all, rest) = rest.split_once("<cell>").unwrap();
    let (cell_again, off) = rest.split_once("<off>").unwrap();
    assert!(cell.contains("\x1b[?1002h") && cell.contains("\x1b[?1006h"));
    assert!(!cell.contains("\x1b[?1003h"), "reports every movement");
    assert!(all.contains("\x1b[?1003h"));
    // Switching back has to turn the reports off again.
    let reset = cell_again.find("\x1b[?1003l").expect("still reports all");
    assert!(cell_again[reset..].contains("\x1b[?1002h"));
    assert!(off.contains("\x1b[?1002l") && off.contains("\x1b[?1003l"));
}

/// Never accepts a byte, like the connection of a client that went away.
#[cfg(unix)]
struct Stalled;
#[cfg(unix)]
impl tokio::io::AsyncWrite for Stalled {
    fn poll_write(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
        _: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        std::task::Poll::Pending
    }
    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Pending
    }
    fn poll_shutdown(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        std::task::Poll::Ready(Ok(()))
    }
}

// Otherwise a server leaks a task and a model for every stalled client.
#[cfg(unix)]
#[tokio::test]
async fn a_stalled_writer_does_not_block_cancellation_or_signals() {
    if !pty::is_child() {
        pty::rerun("a_stalled_writer_does_not_block_cancellation_or_signals");
        return;
    }
    let build = |token: &bubbletea_rs::CancellationToken| {
        let builder = Program::<Paste>::builder().context(token.clone());
        builder.input(tokio::io::empty()).output(Stalled).build()
    };
    let wait = Duration::from_millis(100);

    let token = bubbletea_rs::CancellationToken::new();
    let run = tokio::spawn(build(&token).unwrap().run());
    tokio::time::sleep(wait).await;
    token.cancel();
    let done = tokio::time::timeout(LIMIT, run).await;
    assert!(done.expect("ignored the token").unwrap().is_ok());

    for (signal, interrupted) in [(libc::SIGINT, true), (libc::SIGTERM, false)] {
        let run = tokio::spawn(build(&Default::default()).unwrap().run());
        tokio::time::sleep(wait).await;
        // SAFETY: raise() has no preconditions.
        unsafe { libc::raise(signal) };
        let done = tokio::time::timeout(LIMIT, run).await;
        let result = done.expect("ignored the signal").unwrap();
        assert_eq!(matches!(result, Err(Error::Interrupted)), interrupted);
        assert_eq!(result.is_ok(), !interrupted);
    }
}

/// Logs when each message arrives, for tests of command order and timing.
struct Named(&'static str);
fn after(ms: u64, name: &'static str) -> Cmd {
    command::tick(Duration::from_millis(ms), move |_| Box::new(Named(name)))
}
fn now(name: &'static str) -> Cmd {
    Box::pin(async move { Some(Box::new(Named(name)) as Msg) })
}

struct Order(Vec<(&'static str, tokio::time::Instant)>);
thread_local! {
    static START: std::cell::RefCell<Option<Cmd>> = const { std::cell::RefCell::new(None) };
}
impl Model for Order {
    fn init() -> (Self, Option<Cmd>) {
        (Self(Vec::new()), START.take())
    }
    fn update(&mut self, msg: Msg) -> Option<Cmd> {
        if let Some(msg) = msg.downcast_ref::<Named>() {
            self.0.push((msg.0, tokio::time::Instant::now()));
        }
        None
    }
    fn view(&self) -> String {
        String::new()
    }
}

/// Runs `cmd` until it quits. Time is simulated, so the result is exact: names
/// with the milliseconds at which they arrived.
async fn arrivals(cmd: Cmd) -> Vec<(&'static str, u128)> {
    START.set(Some(cmd));
    let program = Program::<Order>::builder()
        .without_renderer()
        .signal_handler(false)
        .build()
        .unwrap();
    let start = tokio::time::Instant::now();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    let order = done.expect("hung").unwrap().0;
    let since = |at: tokio::time::Instant| (at - start).as_millis();
    order.into_iter().map(|(n, at)| (n, since(at))).collect()
}

#[tokio::test(start_paused = true)]
async fn sequence_delivers_each_message_when_it_is_ready() {
    let cmd = command::sequence(vec![
        now("status"),
        after(300, "a"),
        after(300, "b"),
        now("c"),
        command::quit(),
    ]);
    let expected = [("status", 0), ("a", 300), ("b", 600), ("c", 600)];
    assert_eq!(arrivals(cmd).await, expected);
}

#[tokio::test(start_paused = true)]
async fn sequence_keeps_the_order_of_nested_sequences() {
    let inner = |a, b| command::sequence(vec![now(a), after(100, b)]);
    let cmd = command::sequence(vec![
        command::sequence(vec![inner("a", "b"), inner("c", "d")]),
        now("e"),
        command::quit(),
    ]);
    let expected = [("a", 0), ("b", 100), ("c", 100), ("d", 200), ("e", 200)];
    assert_eq!(arrivals(cmd).await, expected);
}

// As in Go. Otherwise "do these at once, then quit" quits before they are done.
#[tokio::test(start_paused = true)]
async fn sequence_waits_for_a_batch() {
    let cmd = command::sequence(vec![
        command::batch(vec![
            after(200, "slow"),
            after(100, "fast"),
            command::sequence(vec![after(100, "x"), after(200, "y")]),
        ]),
        now("then"),
        command::quit(),
    ]);
    let mut got = arrivals(cmd).await;
    got[..2].sort(); // Both arrive at 100ms, in either order
    let expected = [
        ("fast", 100),
        ("x", 100),
        ("slow", 200),
        ("y", 300),
        ("then", 300),
    ];
    assert_eq!(got, expected);
}

#[tokio::test]
async fn panic_in_a_batch_inside_a_sequence_becomes_program_panic() {
    let panics: Cmd = Box::pin(async { panic!("boom-nested") });
    START.set(Some(command::sequence(vec![
        command::batch(vec![panics]),
        after(60_000, "never"),
    ])));
    let program = Program::<Order>::builder()
        .without_renderer()
        .signal_handler(false)
        .build()
        .unwrap();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    match done.expect("the panic was swallowed") {
        Err(Error::ProgramPanic(m)) => assert!(m.contains("boom-nested"), "{m}"),
        other => panic!("expected ProgramPanic, got {:?}", other.err()),
    }
}

// suspend() has to stop the process and deliver ResumeMsg once continued. The
// test re-runs itself as a child, since stopping would freeze the test runner.
#[cfg(unix)]
mod suspend {
    use super::*;
    use std::os::unix::process::{CommandExt, ExitStatusExt};

    const CHILD: &str = "BUBBLETEA_SUSPEND_CHILD";

    model!(Sus, Some(command::suspend()), |m: &mut Sus, msg: Msg| {
        if msg.is::<bubbletea_rs::SuspendMsg>() {
            m.0 = 1;
        }
        (m.0 == 1 && msg.is::<bubbletea_rs::ResumeMsg>()).then(command::quit)
    });

    // Reaped with waitpid below: Child::wait() cannot report a stop.
    #[allow(clippy::zombie_processes)]
    #[tokio::test]
    async fn suspend_stops_the_process_and_resumes_it() {
        if std::env::var_os(CHILD).is_some() {
            let program = Program::<Sus>::builder().without_renderer().build();
            let done = tokio::time::timeout(LIMIT, program.unwrap().run()).await;
            assert!(done.expect("no ResumeMsg").is_ok());
            return;
        }

        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "suspend::suspend_stops_the_process_and_resumes_it",
            ])
            .env(CHILD, "1")
            .stdout(std::process::Stdio::null())
            // Its own group, so only the child is stopped.
            .process_group(0)
            .spawn()
            .unwrap();
        let pid = child.id() as libc::pid_t;

        let mut status = 0;
        // SAFETY: `status` outlives both calls; kill() has no preconditions.
        unsafe {
            assert_eq!(libc::waitpid(pid, &mut status, libc::WUNTRACED), pid);
            assert!(libc::WIFSTOPPED(status), "child did not stop: {status:#x}");
            libc::kill(-pid, libc::SIGCONT);
            assert_eq!(libc::waitpid(pid, &mut status, 0), pid);
        }
        let status = std::process::ExitStatus::from_raw(status);
        assert!(status.success(), "{status}");
    }
}

#[test]
fn zero_event_channel_buffer_returns_configuration_error() {
    match Program::<NotSync>::builder()
        .without_renderer()
        .event_channel_buffer(Some(0))
        .build()
    {
        Err(Error::Configuration(msg)) => {
            assert!(msg.contains("greater than 0"), "unexpected message: {msg}");
        }
        Err(other) => panic!("expected Configuration error, got {other:?}"),
        Ok(_) => panic!("expected Configuration error, got Ok"),
    }
}

model!(
    PrintCmds,
    Some(command::sequence(vec![
        command::println("line one".to_string()),
        command::printf("part ".to_string()),
        command::printf("two".to_string()),
        command::quit(),
    ])),
    |_: &mut PrintCmds, _: Msg| None
);

#[tokio::test]
async fn println_and_printf_commands_write_to_output_writer() {
    // With renderer (Terminal)
    let rec = Recorder::default();
    let program = Program::<PrintCmds>::builder()
        .signal_handler(false)
        .output(rec.clone())
        .build()
        .unwrap();
    tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();
    let joined: Vec<u8> = rec.0.lock().unwrap().concat();
    let text = String::from_utf8_lossy(&joined);
    assert!(text.contains("line one\r\n"), "missing println: {text:?}");
    assert!(text.contains("part two"), "missing printf: {text:?}");

    // Without renderer
    let rec = Recorder::default();
    let program = Program::<PrintCmds>::builder()
        .without_renderer()
        .signal_handler(false)
        .output(rec.clone())
        .build()
        .unwrap();
    tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();
    let joined: Vec<u8> = rec.0.lock().unwrap().concat();
    let text = String::from_utf8_lossy(&joined);
    assert_eq!(text, "line one\npart two");
}

#[tokio::test]
async fn kill_and_quit_succeed_when_bounded_channel_is_full() {
    // kill()
    let program = Program::<NotSync>::builder()
        .without_renderer()
        .signal_handler(false)
        .event_channel_buffer(Some(1))
        .build()
        .unwrap();
    program.send(Box::new(Tick)).unwrap();
    assert!(matches!(
        program.send(Box::new(Tick)),
        Err(Error::ChannelFull)
    ));
    program.kill();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    assert!(matches!(done.expect("hung"), Err(Error::ProgramKilled)));

    // quit()
    let program = Program::<NotSync>::builder()
        .without_renderer()
        .signal_handler(false)
        .event_channel_buffer(Some(1))
        .build()
        .unwrap();
    program.send(Box::new(Tick)).unwrap();
    assert!(matches!(
        program.send(Box::new(Tick)),
        Err(Error::ChannelFull)
    ));
    program.quit();
    let done = tokio::time::timeout(LIMIT, program.run()).await;
    assert!(done.expect("hung").is_ok());
}

#[tokio::test]
async fn catch_panics_false_propagates_command_panic() {
    let program = Program::<PanicCmd>::builder()
        .without_renderer()
        .signal_handler(false)
        .catch_panics(false)
        .build()
        .unwrap();
    let done = tokio::time::timeout(LIMIT, tokio::spawn(program.run())).await;
    match done.expect("hung") {
        Err(join_err) => assert!(
            join_err.is_panic(),
            "expected panic JoinError, got {join_err:?}"
        ),
        Ok(res) => panic!("expected task panic, got {:?}", res.err()),
    }
}

struct CustomInitModel {
    value: i32,
    received: Vec<String>,
}

impl Model for CustomInitModel {
    fn init() -> (Self, Option<Cmd>) {
        panic!("M::init() must not be called when with_model is used");
    }

    fn update(&mut self, msg: Msg) -> Option<Cmd> {
        if let Some(s) = msg.downcast_ref::<String>() {
            self.received.push(s.clone());
            self.value += 1;
        }
        None
    }

    fn view(&self) -> String {
        format!("{}", self.value)
    }
}

#[tokio::test]
async fn with_model_and_program_handle_work_end_to_end() {
    let program = Program::with_model(CustomInitModel {
        value: 10,
        received: Vec::new(),
    })
    .without_renderer()
    .signal_handler(false)
    .build()
    .unwrap();
    let handle = program.handle();
    assert!(!handle.is_finished());

    let task = tokio::spawn(program.run());
    handle.send_msg("alpha".to_string()).unwrap();
    handle.send_msg("beta".to_string()).unwrap();
    handle.quit();

    let model = tokio::time::timeout(LIMIT, task)
        .await
        .expect("hung")
        .unwrap()
        .unwrap();
    handle.wait().await;
    assert!(handle.is_finished());
    assert_eq!(model.value, 12);
    assert_eq!(model.received, vec!["alpha", "beta"]);
}

#[tokio::test]
async fn with_model_and_cmd_runs_startup_command() {
    let program = Program::<CustomInitModel>::builder()
        .with_model_and_cmd(
            CustomInitModel {
                value: 100,
                received: Vec::new(),
            },
            Some(command::sequence(vec![
                command::msg("boot".to_string()),
                command::quit(),
            ])),
        )
        .without_renderer()
        .signal_handler(false)
        .build()
        .unwrap();
    let model = tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();
    assert_eq!(model.value, 101);
    assert_eq!(model.received, vec!["boot"]);
}

#[tokio::test]
async fn immediate_commands_fast_path_without_spawning_tasks() {
    struct FastPath(usize);
    impl Model for FastPath {
        fn init() -> (Self, Option<Cmd>) {
            (Self(0), Some(command::msg(Tick)))
        }
        fn update(&mut self, msg: Msg) -> Option<Cmd> {
            if msg.is::<Tick>() {
                self.0 += 1;
                if self.0 < 10 {
                    return Some(command::msg(Tick));
                }
                return Some(command::quit());
            }
            None
        }
        fn view(&self) -> String {
            String::new()
        }
    }

    let program = Program::<FastPath>::builder()
        .without_renderer()
        .signal_handler(false)
        .memory_monitoring(true)
        .build()
        .unwrap();
    let monitor = program.memory_monitor().unwrap().clone();
    let model = tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();
    assert_eq!(model.0, 10);
    assert_eq!(monitor.get_active_tasks(), 0);
}

#[tokio::test]
async fn cancellation_token_wakes_waiters_and_shares_state() {
    let token = bubbletea_rs::CancellationToken::new();
    let clone = token.clone();
    assert!(!token.is_cancelled());
    assert!(!clone.is_cancelled());

    let waiter = tokio::spawn(async move {
        clone.cancelled().await;
    });
    tokio::task::yield_now().await;
    assert!(!waiter.is_finished());

    token.cancel();
    assert!(token.is_cancelled());
    tokio::time::timeout(LIMIT, waiter).await.unwrap().unwrap();
    // Calling cancelled() after cancellation resolves immediately.
    tokio::time::timeout(LIMIT, token.cancelled())
        .await
        .unwrap();
}

model!(
    SequencePrint,
    Some(command::sequence(vec![
        command::batch(vec![
            command::println("A".to_string()),
            command::println("B".to_string()),
        ]),
        command::println("Z".to_string()),
        command::quit(),
    ])),
    |_: &mut SequencePrint, _: Msg| None
);

#[tokio::test]
async fn println_on_empty_view_is_not_wiped_on_exit() {
    let rec = Recorder::default();
    let program = Program::<SequencePrint>::builder()
        .signal_handler(false)
        .output(rec.clone())
        .build()
        .unwrap();
    tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();
    let joined: Vec<u8> = rec.0.lock().unwrap().concat();
    let text = String::from_utf8_lossy(&joined);
    assert!(text.contains("A\r\n"), "missing A: {text:?}");
    assert!(text.contains("B\r\n"), "missing B: {text:?}");
    assert!(text.contains("Z\r\n"), "missing Z: {text:?}");
    assert!(
        !text.contains("\x1b[2J"),
        "empty view cleared printed output: {text:?}"
    );
}

#[tokio::test]
async fn memory_monitor_tracks_channel_depth_peak_rss_and_handle() {
    struct Burst(usize);
    impl Model for Burst {
        fn init() -> (Self, Option<Cmd>) {
            (Self(0), Some(command::msg(Tick)))
        }
        fn update(&mut self, msg: Msg) -> Option<Cmd> {
            if msg.is::<Tick>() {
                self.0 += 1;
                return Some(if self.0 < 5 {
                    command::msg(Tick)
                } else {
                    command::quit()
                });
            }
            None
        }
        fn view(&self) -> String {
            String::new()
        }
    }

    let program = Program::<Burst>::builder()
        .without_renderer()
        .signal_handler(false)
        .memory_monitoring(true)
        .build()
        .unwrap();
    let handle = program.handle();
    let monitor = handle
        .memory_monitor()
        .expect("handle should expose monitor")
        .clone();

    tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();

    let health = handle.memory_health().expect("handle should expose health");
    assert!(health.is_healthy, "expected healthy: {health}");
    assert!(monitor.get_messages_processed() >= 5);
    assert_eq!(monitor.get_active_tasks(), 0);
    assert_eq!(monitor.get_channel_depth(), 0);
    #[cfg(unix)]
    assert!(
        monitor.get_peak_memory_bytes() > 0,
        "expected non-zero peak RSS on Unix"
    );
}

#[tokio::test]
async fn sequence_with_batch_accounts_and_cleans_up_tasks() {
    struct Nested;
    impl Model for Nested {
        fn init() -> (Self, Option<Cmd>) {
            let cmd = command::sequence(vec![
                command::batch(vec![
                    Box::pin(async {
                        tokio::time::sleep(Duration::from_millis(5)).await;
                        Some(Box::new(Tick) as Msg)
                    }),
                    Box::pin(async {
                        tokio::time::sleep(Duration::from_millis(10)).await;
                        Some(Box::new(Tick) as Msg)
                    }),
                ]),
                command::quit(),
            ]);
            (Self, Some(cmd))
        }
        fn update(&mut self, _: Msg) -> Option<Cmd> {
            None
        }
        fn view(&self) -> String {
            String::new()
        }
    }

    let program = Program::<Nested>::builder()
        .without_renderer()
        .signal_handler(false)
        .memory_monitoring(true)
        .build()
        .unwrap();
    let handle = program.handle();
    tokio::time::timeout(LIMIT, program.run())
        .await
        .expect("hung")
        .unwrap();
    assert_eq!(handle.memory_monitor().unwrap().get_active_tasks(), 0);
}

#[cfg(unix)]
#[tokio::test]
async fn exec_process_kills_child_on_program_kill() {
    #[derive(Debug)]
    struct Sleeper;
    impl Model for Sleeper {
        fn init() -> (Self, Option<Cmd>) {
            let mut cmd = std::process::Command::new("sleep");
            cmd.arg("60");
            (Self, Some(command::exec_process(cmd, |_| Box::new(Tick))))
        }
        fn update(&mut self, _: Msg) -> Option<Cmd> {
            None
        }
        fn view(&self) -> String {
            String::new()
        }
    }

    let program = Program::<Sleeper>::builder()
        .without_renderer()
        .signal_handler(false)
        .build()
        .unwrap();
    let handle = program.handle();
    let task = tokio::spawn(program.run());
    tokio::time::sleep(Duration::from_millis(50)).await;
    handle.kill();
    let res = tokio::time::timeout(LIMIT, task)
        .await
        .expect("hung waiting for exec_process kill")
        .expect("join error");
    assert!(matches!(res, Err(Error::ProgramKilled)), "got {res:?}");
}
