use bubbletea_rs::{KeyMsg, Model, Msg, WindowSizeMsg};
use crossterm::event::{KeyCode, KeyModifiers};

#[path = "../main.rs"]
mod progress_download_main;
use progress_download_main::{
    wait_for_download, AnimatedProgressBar, DownloadMsg, FinalPauseMsg, ProgressDownloadModel,
    ProgressErrMsg, ProgressFrameMsg, ProgressMsg, PROGRESS_CHANNEL,
};
use tokio::sync::mpsc;

fn new_model() -> ProgressDownloadModel {
    ProgressDownloadModel::new(mpsc::unbounded_channel().1)
}

#[test]
fn test_animated_progress_bar_new() {
    let progress = AnimatedProgressBar::new();

    assert_eq!(progress.width, 40);
    assert_eq!(progress.current_percent, 0.0);
    assert_eq!(progress.target_percent, 0.0);
    assert_eq!(progress.animation_speed, 0.15);
}

#[test]
fn test_animated_progress_bar_set_percent() {
    let mut progress = AnimatedProgressBar::new();

    // Set target to 50%
    let cmd = progress.set_percent(0.5);
    assert_eq!(progress.target_percent, 0.5);
    assert_eq!(progress.current_percent, 0.0); // Hasn't animated yet
    assert!(cmd.is_some()); // Should start animation

    // Set to same value - no animation needed
    let cmd = AnimatedProgressBar::new().set_percent(0.0);
    assert!(cmd.is_none()); // No animation needed
}

#[test]
fn test_animated_progress_bar_update_animation() {
    let mut progress = AnimatedProgressBar::new();
    progress.target_percent = 1.0;
    progress.current_percent = 0.0;

    // Should animate toward target
    let cmd = progress.update_animation();
    assert!(progress.current_percent > 0.0);
    assert!(progress.current_percent < 1.0);
    assert!(cmd.is_some()); // Should continue animation

    // When at target, animation should stop
    progress.current_percent = 1.0;
    let cmd = progress.update_animation();
    assert!(cmd.is_none()); // Animation complete
}

#[test]
fn test_animated_progress_bar_percent() {
    let mut progress = AnimatedProgressBar::new();
    progress.current_percent = 0.75;

    assert_eq!(progress.percent(), 0.75);
}

#[test]
fn test_animated_progress_bar_view() {
    let mut progress = AnimatedProgressBar::new();
    progress.current_percent = 0.5;

    let view = progress.view();
    assert!(view.contains("50.0%"));

    // Test 0%
    progress.current_percent = 0.0;
    let view = progress.view();
    assert!(view.contains("0.0%"));

    // Test 100%
    progress.current_percent = 1.0;
    let view = progress.view();
    assert!(view.contains("100.0%"));
}

#[test]
fn test_progress_download_model_new() {
    let model = new_model();

    assert_eq!(model.progress.current_percent, 0.0);
    assert!(model.error.is_none());
}

#[test]
fn test_progress_download_model_init() {
    *PROGRESS_CHANNEL.lock().unwrap() = Some(mpsc::unbounded_channel().1);
    let (model, cmd) = ProgressDownloadModel::init();

    // Should start with default values
    assert_eq!(model.progress.percent(), 0.0);
    assert!(model.error.is_none());

    // Should wait for the download
    assert!(cmd.is_some());
}

#[test]
fn test_update_window_size() {
    let mut model = new_model();

    model.update_window_size(100, 30);
    assert_eq!(model.progress.width, 80); // Max width cap

    // Test smaller window
    model.update_window_size(50, 20);
    assert_eq!(model.progress.width, 41); // 50 - 9 (padding and label)

    // Test very small window
    model.update_window_size(10, 5);
    assert_eq!(model.progress.width, 1); // 10 - 9 (padding and label)
}

#[test]
fn test_progress_message() {
    let mut model = new_model();
    let initial_target = model.progress.target_percent;

    let progress_msg = Box::new(ProgressMsg(0.5)) as Msg;
    let cmd = model.update(progress_msg);

    // Target progress should be updated
    assert_eq!(model.progress.target_percent, 0.5);
    assert_ne!(model.progress.target_percent, initial_target);

    // Should return animation command
    assert!(cmd.is_some());
}

#[test]
fn test_progress_message_completion() {
    let mut model = new_model();

    let progress_msg = Box::new(ProgressMsg(1.0)) as Msg;
    let cmd = model.update(progress_msg);

    // Should update progress to 100%
    assert_eq!(model.progress.target_percent, 1.0);

    // Should return batched commands (pause + quit + animation)
    assert!(cmd.is_some());
}

#[test]
fn test_progress_frame_message() {
    let mut model = new_model();
    model.progress.target_percent = 0.5;
    model.progress.current_percent = 0.0;

    let frame_msg = Box::new(ProgressFrameMsg) as Msg;
    let cmd = model.update(frame_msg);

    // Should animate toward target
    assert!(model.progress.current_percent > 0.0);
    assert!(model.progress.current_percent < 0.5);
    assert!(cmd.is_some()); // Should continue animation
}

#[test]
fn test_progress_error_message() {
    let mut model = new_model();

    let error_msg = Box::new(ProgressErrMsg {
        error: "Network timeout".to_string(),
    }) as Msg;

    let cmd = model.update(error_msg);

    // Should set error
    assert_eq!(model.error, Some("Network timeout".to_string()));

    // Should quit
    assert!(cmd.is_some());
}

#[test]
fn test_final_pause_message() {
    let mut model = new_model();

    let pause_msg = Box::new(FinalPauseMsg) as Msg;
    let cmd = model.update(pause_msg);

    // Should just pause, not quit directly
    assert!(cmd.is_none());
}

#[test]
fn test_window_size_message() {
    let mut model = new_model();

    let size_msg = Box::new(WindowSizeMsg {
        width: 120,
        height: 40,
    }) as Msg;

    let cmd = model.update(size_msg);

    assert_eq!(model.progress.width, 80); // Max width
    assert!(cmd.is_none());
}

#[test]
fn test_key_message_quits() {
    let mut model = new_model();

    let key_msg = Box::new(KeyMsg {
        key: KeyCode::Char('q'),
        modifiers: KeyModifiers::NONE,
    }) as Msg;

    let cmd = model.update(key_msg);

    assert!(cmd.is_some()); // Should quit
}

#[test]
fn test_any_key_quits() {
    let keys = [
        KeyCode::Char('a'),
        KeyCode::Char(' '),
        KeyCode::Enter,
        KeyCode::Esc,
        KeyCode::Tab,
    ];

    for key in keys {
        let mut model = new_model();
        let key_msg = Box::new(KeyMsg {
            key,
            modifiers: KeyModifiers::NONE,
        }) as Msg;

        let cmd = model.update(key_msg);
        assert!(cmd.is_some(), "Key {:?} should quit", key);
    }
}

#[test]
fn test_ctrl_c_quits() {
    let mut model = new_model();

    let key_msg = Box::new(KeyMsg {
        key: KeyCode::Char('c'),
        modifiers: KeyModifiers::CONTROL,
    }) as Msg;

    let cmd = model.update(key_msg);

    assert!(cmd.is_some()); // Should quit
}

#[test]
fn test_view_initial_state() {
    let model = new_model();
    let view = model.view();

    assert!(view.contains("0.0%"));
    assert!(view.contains("Press any key to quit"));

    // Should have proper padding
    assert!(view.starts_with('\n'));
    let lines: Vec<&str> = view.lines().collect();
    assert!(lines.len() >= 4);
    assert!(lines[1].starts_with("  ")); // Progress line has padding
    assert!(lines[3].starts_with("  ")); // Help line has padding
}

#[test]
fn test_view_in_progress() {
    let mut model = new_model();
    model.progress.current_percent = 0.75;

    let view = model.view();

    assert!(view.contains("75.0%"));
    assert!(view.contains("Press any key to quit"));
}

#[test]
fn test_view_with_error() {
    let mut model = new_model();
    model.error = Some("Connection failed".to_string());

    let view = model.view();

    assert!(view.contains("Error downloading: Connection failed"));
    assert!(!view.contains("Press any key to quit"));
}

#[test]
fn test_view_completed() {
    let mut model = new_model();
    model.progress.current_percent = 1.0;

    let view = model.view();

    assert!(view.contains("100.0%"));
}

#[test]
fn test_progress_msg_clone() {
    let msg1 = ProgressMsg(0.5);
    let msg2 = msg1.clone();

    assert_eq!(msg1.0, msg2.0);
}

#[test]
fn test_multiple_progress_updates() {
    let mut model = new_model();

    // Simulate progress updates: 0% -> 25% -> 50% -> 75% -> 100%
    let progress_values = [0.25, 0.5, 0.75, 1.0];

    for &progress in progress_values.iter() {
        let progress_msg = Box::new(ProgressMsg(progress)) as Msg;
        let cmd = model.update(progress_msg);

        assert_eq!(model.progress.target_percent, progress);

        // The first update starts the animation, later ones only move its
        // target.
        assert_eq!(cmd.is_some(), progress == 0.25, "at {progress}");
    }

    // Final state should be 100%
    assert_eq!(model.progress.target_percent, 1.0);
}

#[test]
fn test_animation_progression() {
    let mut progress = AnimatedProgressBar::new();

    // Set target to 100%
    progress.set_percent(1.0);
    assert_eq!(progress.target_percent, 1.0);
    assert_eq!(progress.current_percent, 0.0);

    // Animate several frames
    let mut animation_steps = 0;
    while (progress.current_percent - progress.target_percent).abs() > 0.001
        && animation_steps < 100
    {
        let prev_percent = progress.current_percent;
        progress.update_animation();

        // Should make progress each frame
        assert!(progress.current_percent > prev_percent);
        assert!(progress.current_percent <= 1.0);

        animation_steps += 1;
    }

    // Should eventually reach target
    assert!((progress.current_percent - 1.0).abs() < 0.001);
    assert!(animation_steps > 0); // Should have taken some steps
}

#[test]
fn test_progress_bar_clamp() {
    let mut progress = AnimatedProgressBar::new();

    // Test negative value gets clamped
    progress.set_percent(-0.5);
    assert_eq!(progress.target_percent, 0.0);

    // Test value > 1.0 gets clamped
    progress.set_percent(1.5);
    assert_eq!(progress.target_percent, 1.0);
}

#[test]
fn test_debug_implementations() {
    let progress = AnimatedProgressBar::new();
    let model = new_model();
    let progress_msg = ProgressMsg(0.5);
    let frame_msg = ProgressFrameMsg;
    let error_msg = ProgressErrMsg {
        error: "test".to_string(),
    };
    let pause_msg = FinalPauseMsg;

    // All should implement Debug
    let _ = format!("{:?}", progress);
    let _ = format!("{:?}", model);
    let _ = format!("{:?}", progress_msg);
    let _ = format!("{:?}", frame_msg);
    let _ = format!("{:?}", error_msg);
    let _ = format!("{:?}", pause_msg);
}

#[test]
fn test_edge_case_small_progress_increments() {
    let mut model = new_model();

    // Test very small increment
    let progress_msg = Box::new(ProgressMsg(0.001)) as Msg;
    let _cmd = model.update(progress_msg);

    assert_eq!(model.progress.target_percent, 0.001);
    // Small increment might not trigger animation if current is 0.0
    // That's fine - it's an edge case
}

#[test]
fn test_only_one_animation_runs_at_a_time() {
    let mut progress = AnimatedProgressBar::new();
    assert!(progress.set_percent(0.2).is_some());
    assert!(progress.set_percent(0.4).is_none());

    // The running chain settles on the newest target, then a new one may start
    while progress.update_animation().is_some() {}
    assert_eq!(progress.percent(), 0.4);
    assert!(progress.set_percent(0.6).is_some());
}

#[tokio::test]
async fn test_waiting_skips_to_the_newest_message() {
    let (sender, receiver) = mpsc::unbounded_channel();
    let model = ProgressDownloadModel::new(receiver);
    for i in 1..=100 {
        let _ = sender.send(Box::new(ProgressMsg(i as f64 / 100.0)) as Msg);
    }

    let msg = wait_for_download(model.progress_receiver.clone())
        .await
        .unwrap();
    let news = msg.downcast::<DownloadMsg>().unwrap();
    assert_eq!(news.0.downcast_ref::<ProgressMsg>().unwrap().0, 1.0);

    // No more messages once the download task is gone
    drop(sender);
    assert!(wait_for_download(model.progress_receiver.clone())
        .await
        .is_none());
}

#[test]
fn test_download_message_moves_the_bar_and_keeps_waiting() {
    let mut model = new_model();
    let news = DownloadMsg(Box::new(ProgressMsg(0.5)));
    assert!(model.update(Box::new(news)).is_some());
    assert_eq!(model.progress.target_percent, 0.5);
}

#[test]
fn test_exit_waits_until_the_bar_is_full() {
    let mut model = new_model();
    let _ = model.update(Box::new(ProgressMsg(1.0)) as Msg);

    // Every frame asks for the next one, until the last one schedules the exit
    while model.progress.animating {
        assert!(model.progress.percent() < 1.0);
        assert!(model.update(Box::new(ProgressFrameMsg) as Msg).is_some());
    }
    assert_eq!(model.progress.percent(), 1.0);
}

#[test]
fn test_exits_when_the_last_step_is_too_small_to_animate() {
    let mut model = new_model();
    model.progress.current_percent = 0.9995;

    let cmd = model.update(Box::new(ProgressMsg(1.0)) as Msg);
    assert!(!model.progress.animating);
    assert_eq!(model.progress.percent(), 1.0);
    assert!(cmd.is_some());
}
