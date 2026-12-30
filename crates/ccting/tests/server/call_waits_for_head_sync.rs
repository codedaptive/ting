#![cfg(unix)]

use crate::cli_server::Server;
use crate::fixture::{git, TempDir};
use crate::own_layer_published::{layered, publish};
use crate::process_slot::process_slot;
use ::builder::BuilderRequest;
use serde_json::{json, Value};
use server_host::daemon::ServerPaths;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Fixture {
    _server: Server,
    _temp: TempDir,
    repo: PathBuf,
    state: PathBuf,
    db_path: PathBuf,
    writer: UnixStream,
    reader: BufReader<UnixStream>,
}

fn setup(control: bool, timeout: Option<&str>) -> Fixture {
    let temp = TempDir::new("call-head-sync");
    let repo = temp.path.join("repo");
    let state = temp.path.join("state");
    std::fs::create_dir_all(&repo).unwrap();
    std::fs::create_dir_all(&state).unwrap();
    layered(&repo, None);
    std::fs::write(repo.join("child.rs"), "pub fn existing_leaf() {}\npub fn existing_entry() {}\n").unwrap();
    git(&repo, &["add", "child.rs"]);
    git(&repo, &["commit", "-q", "-m", "initial own layer"]);
    publish(&state, BuilderRequest::Init { id: 1, root: repo.to_str().unwrap().into(), folder: None });

    let server = Server::new(state.clone());
    let mut startup = server.command(&repo);
    startup.env_remove("CCTING_DIR").env("CCTING_NO_WATCH", "1");
    if let Some(timeout) = timeout {
        startup.env("CCTING_FRESH_TIMEOUT_MS", timeout);
    } else {
        startup.env_remove("CCTING_FRESH_TIMEOUT_MS");
    }
    let startup = startup.args(["status", "--json"]).output().unwrap();
    assert!(startup.status.success(), "{}", String::from_utf8_lossy(&startup.stderr));
    let opened = server.command(&repo).env_remove("CCTING_DIR").args(["explore", "existing_entry"]).output().unwrap();
    assert!(opened.status.success(), "{}", String::from_utf8_lossy(&opened.stderr));
    let deadline = Instant::now() + Duration::from_secs(120);
    while !::builder::read_writer_lock_in(&repo, None, ::host_lock::writer::WRITER_LOCK_FILE)
        .is_some_and(|lock| lock.ready == Some(true))
    {
        assert!(Instant::now() < deadline, "builder did not hold the own layer");
        std::thread::yield_now();
    }
    let opened = server.command(&repo).env_remove("CCTING_DIR").args(["explore", "existing_entry"]).output().unwrap();
    assert!(opened.status.success(), "{}", String::from_utf8_lossy(&opened.stderr));
    assert!(String::from_utf8_lossy(&opened.stdout).contains("existing_entry"));
    let db_path = ::cli_host::open_status_over_chain(&state, &repo, None).unwrap().db_path;

    let lock: Value = serde_json::from_slice(&std::fs::read(state.join("server.pid")).unwrap()).unwrap();
    let mut writer = UnixStream::connect(lock["socketPath"].as_str().unwrap()).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(90))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let hello = if control {
        json!({"ccting_client": 1, "pid": std::process::id(), "control": 1})
    } else {
        json!({"ccting_client": 1, "pid": std::process::id(), "launchDir": repo, "focus": [], "tools": ""})
    };
    writeln!(writer, "{hello}").unwrap();
    Fixture { _server: server, _temp: temp, repo, state, db_path, writer, reader }
}

fn move_head(repo: &Path) {
    std::fs::write(repo.join("child.rs"), "pub fn existing_leaf() {}\npub fn existing_entry() { added_middle(); }\npub fn added_middle() { existing_leaf(); }\n").unwrap();
    git(repo, &["add", "child.rs"]);
    git(repo, &["commit", "-q", "-m", "add a call chain"]);
}

fn request(fixture: &mut Fixture, method: &str, params: Value) -> Value {
    writeln!(fixture.writer, "{}", json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})).unwrap();
    let mut line = String::new();
    fixture.reader.read_line(&mut line).unwrap();
    serde_json::from_str(&line).unwrap()
}

fn command(repo: &Path, name: &str, args: &[&str]) -> Value {
    json!({"command": name, "args": args, "launchDir": repo, "start": repo,
        "glyphs": {"unicode": false, "colors": false, "clackUnicode": false}})
}

fn indexed_commit(state: &Path, repo: &Path) -> Option<String> {
    ::builder::open_own_layer(state, repo, None)
        .unwrap()
        .unwrap()
        .own_metadata(::index::INDEXED_AT_COMMIT_KEY)
        .unwrap()
}

#[test]
fn zit_cli_command_waits_for_moved_head() {
    let _slot = process_slot(false);
    let mut failures = Vec::new();
    for (case, name, operand, expected) in [
        ("query new function", "query", "added_middle", "added_middle"),
        ("callers of new function", "callers", "added_middle", "existing_entry"),
        ("callers of existing callee", "callers", "existing_leaf", "added_middle"),
    ] {
        let mut fixture = setup(true, None);
        move_head(&fixture.repo);
        let params = command(&fixture.repo, name, &[operand, "--json"]);
        let reply = request(&mut fixture, "ccting/cliCommand", params);
        let answer = reply["result"]["stdout"].as_str().and_then(|text| serde_json::from_str::<Value>(text).ok());
        let found = answer.as_ref().is_some_and(|answer| {
            if name == "query" {
                answer["results"].as_array().is_some_and(|rows| rows.iter().any(|row| row["node"]["name"] == expected))
            } else {
                answer["callers"].as_array().is_some_and(|rows| rows.iter().any(|row| row["name"] == expected))
            }
        });
        if reply["id"] != 1 || reply["result"]["exitCode"] != 0 || !found {
            failures.push(format!("{case}: expected {expected}, reply: {reply}"));
        }
        let log_path = ServerPaths::for_state_dir(&fixture.state).unwrap().log_file;
        let log = std::fs::read_to_string(&log_path).unwrap();
        let waits: Vec<_> = log.lines().filter(|line| line.starts_with("call-wait")).collect();
        assert_eq!(waits.len(), 1, "{case}: {log}");
        let prefix = format!("call-wait call={} folder={} cause=head-sync job=- waited_ms=", reply["id"], fixture.repo.display());
        assert!(waits[0].strip_prefix(&prefix).is_some_and(|ms| !ms.is_empty() && ms.bytes().all(|b| b.is_ascii_digit())), "{case}: {log}");

        let params = command(&fixture.repo, name, &[operand, "--json"]);
        let no_move = request(&mut fixture, "ccting/cliCommand", params);
        assert_eq!(no_move["id"], 1, "{case}: {no_move}");
        assert_eq!(no_move["result"]["exitCode"], 0, "{case}: {no_move}");
        let log = std::fs::read_to_string(&log_path).unwrap();
        assert_eq!(log.lines().filter(|line| line.starts_with("call-wait")).count(), 1, "{case}: {log}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_tool_call_waits_for_moved_head() {
    let _slot = process_slot(false);
    let mut failures = Vec::new();
    for (case, control, method) in [
        ("CLI tool call", true, "ccting/cliToolCall"),
        ("MCP tool call", false, "tools/call"),
    ] {
        let mut fixture = setup(control, None);
        move_head(&fixture.repo);
        let params = json!({"name": "callers", "start": fixture.repo,
            "arguments": {"projectPath": fixture.repo, "symbol": "existing_leaf", "format": "json"}});
        let reply = request(&mut fixture, method, params);
        let answer = reply["result"]["content"][0]["text"].as_str().and_then(|text| serde_json::from_str::<Value>(text).ok());
        let found = answer.as_ref().is_some_and(|answer| answer["callers"].as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["name"] == "added_middle")));
        if reply["id"] != 1 || reply["result"]["isError"] == true || !found {
            failures.push(format!("{case}: expected added_middle, reply: {reply}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_cli_command_answers_indexed_results_marked_stale_past_bound() {
    let _slot = process_slot(false);
    let mut failures = Vec::new();
    for (case, bound, detail, lock_sync) in [
        ("check not answered", "0", "the check of HEAD did not answer", false),
        ("sync past bound", "1000", "a sync to HEAD is in progress", true),
    ] {
        let mut fixture = setup(true, Some(bound));
        move_head(&fixture.repo);
        let lock = lock_sync.then(|| {
            let db = rusqlite::Connection::open(&fixture.db_path).unwrap();
            let mode: String = db.query_row("PRAGMA journal_mode", [], |row| row.get(0)).unwrap();
            assert_eq!(mode.to_lowercase(), "wal", "{case}");
            db.execute_batch("BEGIN IMMEDIATE").unwrap();
            db
        });
        let params = command(&fixture.repo, "query", &["existing_entry", "--json"]);
        let reply = request(&mut fixture, "ccting/cliCommand", params);
        if let Some(db) = lock {
            db.execute_batch("ROLLBACK").unwrap();
        }
        let answer = reply["result"]["stdout"].as_str().and_then(|text| serde_json::from_str::<Value>(text).ok());
        let stale = answer.as_ref().is_some_and(|answer| {
            answer["completeness"]["complete"] == false
                && answer["completeness"]["reasons"].as_array().is_some_and(|reasons| reasons.iter().any(|reason| {
                    reason["kind"] == "stale" && reason["detail"].as_str().is_some_and(|text| text.contains(detail))
                }))
        });
        let found = answer.as_ref().is_some_and(|answer| answer["results"].as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["node"]["name"] == "existing_entry")));
        if reply["result"]["exitCode"] != 0 || !stale || !found {
            failures.push(format!("{case}: expected existing_entry and stale reason containing {detail:?}, reply: {reply}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_prompt_hook_does_not_sync_moved_head() {
    let _slot = process_slot(false);
    let mut fixture = setup(true, None);
    let old_commit = indexed_commit(&fixture.state, &fixture.repo).unwrap();
    let head = std::process::Command::new("git").current_dir(&fixture.repo).args(["rev-parse", "HEAD"]).output().unwrap();
    assert!(head.status.success());
    assert_eq!(old_commit, String::from_utf8(head.stdout).unwrap().trim());
    move_head(&fixture.repo);
    let mut params = command(&fixture.repo, "prompt-hook", &[]);
    params["stdin"] = json!(json!({"prompt": "where is existing_entry defined", "cwd": fixture.repo}).to_string());
    let reply = request(&mut fixture, "ccting/cliCommand", params);
    assert_eq!(reply["result"]["exitCode"], 0, "{reply}");
    assert!(reply["result"]["stdout"].as_str().is_some_and(|stdout| stdout.lines().any(|line| {
        line == "Stale: the index is behind HEAD; this answer is from the last indexed revision, and a sync to HEAD has not run."
    })), "{reply}");
    assert_eq!(indexed_commit(&fixture.state, &fixture.repo).as_deref(), Some(old_commit.as_str()));
    let params = command(&fixture.repo, "query", &["added_middle", "--json"]);
    let reply = request(&mut fixture, "ccting/cliCommand", params);
    assert_eq!(reply["result"]["exitCode"], 0, "{reply}");
    let answer: Value = serde_json::from_str(reply["result"]["stdout"].as_str().unwrap()).unwrap();
    assert!(answer["results"].as_array().unwrap().iter().any(|row| row["node"]["name"] == "added_middle"), "{answer}");
}
