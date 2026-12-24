use std::collections::HashMap;
use std::process::Command as StdCommand;

use bubbletea_rs::{command, Model, Msg, Program};

#[derive(Debug, Clone)]
struct DummyModel;

impl Model for DummyModel {
    fn init() -> (Self, Option<bubbletea_rs::Cmd>) {
        (Self, None)
    }

    fn update(&mut self, _msg: Msg) -> Option<bubbletea_rs::Cmd> {
        None
    }

    fn view(&self) -> String {
        String::new()
    }
}

#[derive(Debug)]
struct EnvOut(String);

static ENV_TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test]
async fn test_exec_process_uses_configured_environment() {
    let _guard = ENV_TEST_LOCK.lock().await;
    // Arrange: build a Program that sets COMMAND_ENV
    let mut env = HashMap::new();
    env.insert("MY_VAR".to_string(), "hello-world".to_string());

    // Building is sufficient to set the global env; we don't need to run the program.
    let _program: Program<DummyModel> = Program::<DummyModel>::builder()
        .with_environment(env)
        .without_renderer()
        .build()
        .expect("program build");

    // Prepare a platform-appropriate command that echos the environment variable.
    #[cfg(windows)]
    let cmd = {
        let mut c = StdCommand::new("cmd");
        c.args(["/C", "echo %MY_VAR%"]);
        c
    };

    #[cfg(not(windows))]
    let cmd = {
        let mut c = StdCommand::new("sh");
        c.args(["-c", "printf %s \"$MY_VAR\""]);
        c
    };

    let fut = command::exec_process(cmd, |res| match res {
        Ok(output) => {
            let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
            Box::new(EnvOut(s)) as Msg
        }
        Err(e) => Box::new(EnvOut(format!("ERR:{e}"))) as Msg,
    });

    // Act: run the command
    let msg = fut.await.expect("command produced a message");

    // Assert: downcast and compare
    let out = msg.downcast_ref::<EnvOut>().expect("EnvOut msg");
    assert_eq!(out.0, "hello-world");
}

#[tokio::test]
async fn test_consecutive_programs_override_command_environment() {
    let _guard = ENV_TEST_LOCK.lock().await;

    for expected in ["first-env", "second-env"] {
        let mut env = HashMap::new();
        env.insert("BUBBLETEA_MULTI_ENV".to_string(), expected.to_string());
        let _program: Program<DummyModel> = Program::<DummyModel>::builder()
            .without_renderer()
            .with_environment(env)
            .build()
            .expect("program build");

        #[cfg(windows)]
        let cmd = {
            let mut c = StdCommand::new("cmd");
            c.args(["/C", "echo %BUBBLETEA_MULTI_ENV%"]);
            c
        };
        #[cfg(not(windows))]
        let cmd = {
            let mut c = StdCommand::new("sh");
            c.args(["-c", "printf %s \"$BUBBLETEA_MULTI_ENV\""]);
            c
        };

        let msg = command::exec_process(cmd, |res| match res {
            Ok(out) => Box::new(EnvOut(
                String::from_utf8_lossy(&out.stdout).trim().to_string(),
            )) as Msg,
            Err(e) => Box::new(EnvOut(format!("ERR:{e}"))) as Msg,
        })
        .await
        .expect("exec_process produced a message");
        assert_eq!(msg.downcast_ref::<EnvOut>().unwrap().0, expected);
    }
}
