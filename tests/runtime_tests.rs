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
static STOP: std::sync::OnceLock<tokio_util::sync::CancellationToken> = std::sync::OnceLock::new();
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

// Go sends the size at startup. Without it, layouts keep their built-in default
// until the user happens to resize. Needs a terminal, so the test re-runs itself
// inside a pseudo-terminal of a known size.
#[cfg(unix)]
mod startup_size {
    use super::*;
    use bubbletea_rs::WindowSizeMsg;
    use std::os::fd::{FromRawFd, OwnedFd};
    use std::os::unix::process::CommandExt;

    const CHILD: &str = "BUBBLETEA_SIZE_CHILD";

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
        if std::env::var_os(CHILD).is_some() {
            let program = Program::<Size>::builder().build().unwrap();
            let done = tokio::time::timeout(LIMIT, program.run()).await;
            assert_eq!(done.expect("hung").unwrap().0, [(53, 17)]);
            return;
        }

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
        cmd.args(["--exact", "startup_size::is_sent_once"])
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
            let _ = std::io::copy(&mut std::fs::File::from(master), &mut std::io::sink());
        });
        assert!(child.wait().unwrap().success());
        reader.join().unwrap();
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
