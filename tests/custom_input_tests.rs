use bubbletea_rs::{InputHandler, InputSource, KeyMsg, Msg};
use crossterm::event::{KeyCode, KeyModifiers};
use std::io::Cursor;
use tokio::sync::mpsc;

#[tokio::test]
async fn test_input_source_terminal() {
    let (event_tx, _event_rx) = mpsc::unbounded_channel::<Msg>();
    let input_handler = InputHandler::new(event_tx);

    // Verify the input handler uses terminal input by default
    match input_handler.input_source {
        InputSource::Terminal => {} // This is what we expect
        InputSource::Custom(_) => panic!("Expected Terminal input source"),
    }
}

#[tokio::test]
async fn test_input_source_custom() {
    let (event_tx, _event_rx) = mpsc::unbounded_channel::<Msg>();
    let test_input = Cursor::new("hello\n");
    let input_source = InputSource::Custom(Box::pin(test_input));
    let input_handler = InputHandler::with_source(event_tx, input_source);

    // Verify the input handler uses custom input
    match input_handler.input_source {
        InputSource::Custom(_) => {} // This is what we expect
        InputSource::Terminal => panic!("Expected Custom input source"),
    }
}

#[tokio::test]
async fn test_custom_input_processing() {
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<Msg>();
    let test_input = Cursor::new("ab\n");
    let input_source = InputSource::Custom(Box::pin(test_input));
    let input_handler = InputHandler::with_source(event_tx, input_source);

    // Run the input handler in a background task
    let handle = tokio::spawn(async move {
        let _ = input_handler.run().await;
    });

    // Collect messages
    let mut messages = Vec::new();

    // We expect: 'a', 'b', Enter
    for _ in 0..3 {
        if let Some(msg) = event_rx.recv().await {
            messages.push(msg);
        }
    }

    // Verify we got the expected messages
    assert_eq!(messages.len(), 3);

    // Check first character 'a'
    let key_msg = messages[0].downcast_ref::<KeyMsg>().unwrap();
    assert_eq!(key_msg.key, KeyCode::Char('a'));
    assert_eq!(key_msg.modifiers, KeyModifiers::NONE);

    // Check second character 'b'
    let key_msg = messages[1].downcast_ref::<KeyMsg>().unwrap();
    assert_eq!(key_msg.key, KeyCode::Char('b'));
    assert_eq!(key_msg.modifiers, KeyModifiers::NONE);

    // Check Enter key
    let key_msg = messages[2].downcast_ref::<KeyMsg>().unwrap();
    assert_eq!(key_msg.key, KeyCode::Enter);
    assert_eq!(key_msg.modifiers, KeyModifiers::NONE);

    // Clean up the background task
    handle.abort();
}

#[tokio::test]
async fn test_custom_input_empty_line() {
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<Msg>();
    let test_input = Cursor::new("\n");
    let input_source = InputSource::Custom(Box::pin(test_input));
    let input_handler = InputHandler::with_source(event_tx, input_source);

    // Run the input handler in a background task
    let handle = tokio::spawn(async move {
        let _ = input_handler.run().await;
    });

    // We should only get an Enter key for an empty line
    let msg = event_rx.recv().await.unwrap();
    let key_msg = msg.downcast_ref::<KeyMsg>().unwrap();
    assert_eq!(key_msg.key, KeyCode::Enter);
    assert_eq!(key_msg.modifiers, KeyModifiers::NONE);

    // Clean up the background task
    handle.abort();
}

#[tokio::test]
async fn test_custom_input_multiple_lines() {
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<Msg>();
    let test_input = Cursor::new("hi\nbye\n");
    let input_source = InputSource::Custom(Box::pin(test_input));
    let input_handler = InputHandler::with_source(event_tx, input_source);

    // Run the input handler in a background task
    let handle = tokio::spawn(async move {
        let _ = input_handler.run().await;
    });

    // Collect messages
    let mut messages = Vec::new();

    // We expect: 'h', 'i', Enter, 'b', 'y', 'e', Enter
    for _ in 0..7 {
        if let Some(msg) = event_rx.recv().await {
            messages.push(msg);
        }
    }

    // Verify we got the expected messages
    assert_eq!(messages.len(), 7);

    // Check the sequence: h, i, Enter, b, y, e, Enter
    let expected_keys = [
        KeyCode::Char('h'),
        KeyCode::Char('i'),
        KeyCode::Enter,
        KeyCode::Char('b'),
        KeyCode::Char('y'),
        KeyCode::Char('e'),
        KeyCode::Enter,
    ];

    for (i, expected_key) in expected_keys.iter().enumerate() {
        let key_msg = messages[i].downcast_ref::<KeyMsg>().unwrap();
        assert_eq!(key_msg.key, *expected_key);
        assert_eq!(key_msg.modifiers, KeyModifiers::NONE);
    }

    // Clean up the background task
    handle.abort();
}

#[tokio::test]
async fn test_custom_input_eof() {
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<Msg>();
    let test_input = Cursor::new("test"); // No newline, will hit EOF
    let input_source = InputSource::Custom(Box::pin(test_input));
    let input_handler = InputHandler::with_source(event_tx, input_source);

    // Run the input handler in a background task
    let handle = tokio::spawn(async move {
        let result = input_handler.run().await;
        assert!(result.is_ok()); // Should complete successfully on EOF
    });

    // Collect messages - should get 't', 'e', 's', 't' but no Enter
    let mut messages = Vec::new();

    for _ in 0..4 {
        if let Some(msg) = event_rx.recv().await {
            messages.push(msg);
        } else {
            break;
        }
    }

    // Verify we got the expected messages
    assert_eq!(messages.len(), 4);

    let expected_chars = ['t', 'e', 's', 't'];
    for (i, expected_char) in expected_chars.iter().enumerate() {
        let key_msg = messages[i].downcast_ref::<KeyMsg>().unwrap();
        assert_eq!(key_msg.key, KeyCode::Char(*expected_char));
        assert_eq!(key_msg.modifiers, KeyModifiers::NONE);
    }

    // Wait for the handler to complete
    let _ = handle.await;
}

/// Feeds `chunks` one at a time to a reader that stays open, and returns the
/// keys that arrive for each of them.
async fn keys_per_chunk(chunks: &[&[u8]]) -> Vec<Vec<KeyCode>> {
    use tokio::io::AsyncWriteExt;
    let (event_tx, mut event_rx) = mpsc::unbounded_channel::<Msg>();
    let (mut writer, reader) = tokio::io::duplex(64);
    let handler = InputHandler::with_source(event_tx, InputSource::Custom(Box::pin(reader)));
    let handle = tokio::spawn(handler.run());

    let mut result = Vec::new();
    for chunk in chunks {
        writer.write_all(chunk).await.unwrap();
        // Simulated time only moves on once the handler waits for more input.
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        let mut keys = Vec::new();
        while let Ok(msg) = event_rx.try_recv() {
            keys.push(msg.downcast_ref::<KeyMsg>().unwrap().key);
        }
        result.push(keys);
    }
    assert!(!handle.is_finished(), "the handler gave up on the input");
    result
}

// Somebody typing over a connection sends single keys, and `\r` for Enter.
#[tokio::test(start_paused = true)]
async fn test_custom_input_does_not_wait_for_a_newline() {
    use KeyCode::{Char, Enter};
    let keys = keys_per_chunk(&[b"q", b"\r", b"a\r\nb", b"\r", b"\n", b"\n\r", b"\rx"]).await;
    let expected = [
        vec![Char('q')],
        vec![Enter],
        vec![Char('a'), Enter, Char('b')],
        vec![Enter], // The next chunk completes this `\r\n`
        vec![],
        vec![Enter, Enter],
        vec![Enter, Char('x')],
    ];
    assert_eq!(keys, expected);
}

#[tokio::test(start_paused = true)]
async fn test_custom_input_decodes_split_and_invalid_utf8() {
    use KeyCode::Char;
    let keys = keys_per_chunk(&[b"\xe4\xb8", b"\x96!", b"a\xffb", b"\xe4\xb8", b"c"]).await;
    let expected = [
        vec![],
        vec![Char('世'), Char('!')],
        vec![Char('a'), Char('\u{fffd}'), Char('b')],
        vec![],
        vec![Char('\u{fffd}'), Char('c')],
    ];
    assert_eq!(keys, expected);
}
