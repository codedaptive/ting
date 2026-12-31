// codechi:test zut
use super::socket_exchange::skips_reply_read;
#[cfg(unix)]
use super::socket_exchange;
#[cfg(unix)]
use serde_json::json;
#[cfg(unix)]
use std::io::{BufRead, BufReader, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;

/// The read is skipped only for a last frame the server does not answer, on a pipe with no half-close.
#[test]
fn only_a_last_unanswered_frame_on_a_pipe_skips_the_read() {
    let notification = r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#;
    let request = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let rows = [
        ("last notification, no half-close", notification, true, true, true),
        ("last request, no half-close", request, true, true, false),
        ("notification not last, no half-close", notification, false, true, false),
        ("last notification, half-close", notification, true, false, false),
        ("last request, half-close", request, true, false, false),
    ];
    let wrong: Vec<&str> = rows
        .iter()
        .filter(|(_, frame, last, no_half_close, skips)| {
            skips_reply_read(frame, *last, *no_half_close) != *skips
        })
        .map(|(name, ..)| *name)
        .collect();
    assert!(wrong.is_empty(), "rows answered wrongly: {wrong:?}");
}

/// A peer that reads lines from `server` and answers each with `answer(line)` (None: no reply), until EOF.
#[cfg(unix)]
fn peer(
    server: UnixStream,
    answer: fn(&str) -> Option<String>,
) -> std::thread::JoinHandle<Vec<String>> {
    std::thread::spawn(move || {
        let mut writer = server.try_clone().unwrap();
        let mut seen = Vec::new();
        for line in BufReader::new(server).lines().map_while(Result::ok) {
            if let Some(reply) = answer(&line) {
                writeln!(writer, "{reply}").unwrap();
            }
            seen.push(line);
        }
        seen
    })
}

#[cfg(unix)]
#[test]
fn each_frame_gets_the_next_reply_line() {
    let (mut client, server) = UnixStream::pair().unwrap();
    let seen = peer(server, |line| Some(format!("{{\"echo\":{line}}}")));
    let first = socket_exchange(&mut client, r#"{"id":1}"#, false);
    assert_eq!(first, Ok(Some(json!({"echo": {"id": 1}}))));
    let second = socket_exchange(&mut client, r#"{"id":2}"#, true);
    assert_eq!(second, Ok(Some(json!({"echo": {"id": 2}}))));
    drop(client);
    assert_eq!(seen.join().unwrap(), vec![r#"{"id":1}"#, r#"{"id":2}"#]);
}

#[cfg(unix)]
#[test]
fn a_last_frame_without_a_reply_is_none_and_one_that_is_not_last_is_an_error() {
    let (mut client, server) = UnixStream::pair().unwrap();
    let seen = peer(server, |_| None);
    assert_eq!(socket_exchange(&mut client, r#"{"n":1}"#, true), Ok(None));
    assert_eq!(seen.join().unwrap(), vec![r#"{"n":1}"#]);

    let (mut client, server) = UnixStream::pair().unwrap();
    drop(server);
    let err = socket_exchange(&mut client, "{}", false).unwrap_err();
    assert!(err.contains("Ting server"), "{err}");
}

#[cfg(unix)]
#[test]
fn a_reply_that_is_not_json_is_an_error() {
    let (mut client, server) = UnixStream::pair().unwrap();
    let _seen = peer(server, |_| Some("not json".to_string()));
    let err = socket_exchange(&mut client, "{}", true).unwrap_err();
    assert!(err.contains("not JSON"), "{err}");
}
