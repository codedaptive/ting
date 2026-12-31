// codechi:test zit
use super::{bot_failure, read_rpc_frame, BotExit};
use serde_json::json;
use std::io::{Cursor, Read};

#[test]
fn a_given_frame_or_a_multi_line_stdin_frame_parses() {
    let mut nothing = Cursor::new(Vec::new());
    assert_eq!(
        read_rpc_frame(
            Some(r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#),
            &mut nothing
        ),
        Ok(json!({"jsonrpc": "2.0", "id": 1, "method": "ping"}))
    );
    let mut stdin =
        Cursor::new(b"{\n  \"jsonrpc\": \"2.0\",\n  \"method\": \"ping\"\n}\n".to_vec());
    assert_eq!(
        read_rpc_frame(None, &mut stdin),
        Ok(json!({"jsonrpc": "2.0", "method": "ping"}))
    );
}

#[test]
fn a_frame_that_is_not_an_object_is_a_usage_error() {
    let mut nothing = Cursor::new(Vec::new());
    let refused = Err(bot_failure(
        BotExit::Usage,
        "the rpc frame is not a JSON object",
    ));
    assert_eq!(read_rpc_frame(Some("[1]"), &mut nothing), refused);
    assert_eq!(read_rpc_frame(Some("{oops"), &mut nothing), refused);
    assert_eq!(read_rpc_frame(None, &mut nothing), refused);
}

#[test]
fn an_oversized_or_non_utf8_stdin_frame_is_refused() {
    let mut endless = std::io::repeat(b' ');
    let outcome = read_rpc_frame(None, &mut endless).unwrap_err();
    assert_eq!(outcome.exit, BotExit::Usage);
    assert!(outcome.stdout.unwrap()["error"]
        .as_str()
        .unwrap()
        .contains("exceeds the 4194304 byte limit"));
    let mut bad = Cursor::new(vec![0xff, 0xfe]);
    assert_eq!(
        read_rpc_frame(None, &mut bad),
        Err(bot_failure(
            BotExit::Usage,
            "the rpc frame on stdin is not valid UTF-8"
        ))
    );
}

#[test]
fn a_failed_read_is_exit_1() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("broken pipe"))
        }
    }
    let outcome = read_rpc_frame(None, &mut Broken).unwrap_err();
    assert_eq!(outcome.exit, BotExit::Transport);
}
