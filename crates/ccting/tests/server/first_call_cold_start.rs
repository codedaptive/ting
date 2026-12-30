// codechi:test zit
use crate::cli_server::Server;
use crate::fixture::{init_repo, TempDir};
use server_host::daemon::ServerPaths;
use std::process::Stdio;
use std::time::{Duration, Instant};

fn call_line<'a>(line: &'a str, step: &str) -> Option<(&'a str, &'a str)> {
    let mut fields = line.strip_prefix("[Ting daemon] ")?.split_whitespace();
    let time = fields.next()?;
    if fields.next()? != "call" { return None; }
    let id = fields.next()?;
    if fields.next()? != "ccting/cliToolCall" || fields.next()? != step || fields.next().is_some() {
        return None;
    }
    Some((time, id))
}

fn utc_timestamp_shape(time: &str) -> bool {
    let bytes = time.as_bytes();
    bytes.len() == 24 && bytes.iter().enumerate().all(|(i, b)| match i {
        4 | 7 => *b == b'-',
        10 => *b == b'T',
        13 | 16 => *b == b':',
        19 => *b == b'.',
        23 => *b == b'Z',
        _ => b.is_ascii_digit(),
    })
}

#[test]
fn zit_a_call_that_cold_starts_the_server_answers_and_server_log_has_its_steps() {
    let tmp = TempDir::new("cold-first-call");
    let repo = init_repo(&tmp.path.join("repo"));
    let state = tmp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let paths = ServerPaths::for_state_dir(&state).unwrap();
    let built = index::build_project_index(
        &repo,
        &store::location::database_path(&repo),
        &index::IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..::index::IndexOptions::default() },
        Duration::ZERO,
        &mut |_| {},
        None,
    ).unwrap();
    assert!(built.success, "{built:?}");
    assert!(!paths.pid_file.exists(), "no server before the call");
    let server = Server::new(state);
    let mut child = server.command(&repo)
        .args(["explore", "x"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("cold-start call did not exit");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(!String::from_utf8_lossy(&output.stdout).trim().is_empty());
    let log = std::fs::read_to_string(&paths.log_file).unwrap();
    assert!(log.lines().any(|line| line.contains("Listening on")), "{log}");
    let (received_time, received_id) = log.lines().find_map(|line| call_line(line, "received"))
        .unwrap_or_else(|| panic!("missing ccting/cliToolCall received: {log}"));
    let (answer_time, answer_id) = log.lines().filter_map(|line| call_line(line, "answer"))
        .find(|(_, id)| *id == received_id)
        .unwrap_or_else(|| panic!("missing ccting/cliToolCall answer for {received_id}: {log}"));
    for time in [received_time, answer_time] {
        assert!(utc_timestamp_shape(time), "invalid timestamp {time}: {log}");
    }
    let id: serde_json::Value = serde_json::from_str(answer_id).expect("request id is JSON text");
    assert!(id.is_number() || id.is_string(), "{id}");
}
