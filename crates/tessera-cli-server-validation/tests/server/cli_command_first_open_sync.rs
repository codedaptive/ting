//! A CLI control request opens an old index through the real server and builder while a foreign writer holds it.

#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ::host_lock_index::writer_pid_path;
use ::host_lock_writer::{WriterLockInfo, WRITER_LOCK_FILE};

use ::server_core_projects::projects::OpenProjects;
use server_host_builder::BuilderOnDemand;
use ::server_builder_api::ProjectBuilder;
use ::server_host_daemon::daemon::Daemon;
use ::ccsrv_daemon::ServerPaths;
use ::server_host_session::engine::Engine;
use ::store_location::database_path;
use ::graph_data::{IndexCompletion, StoreBatch};
use ::store_handle::Store;
use serde_json::{json, Value};

use super::fixture::{init_repo, TempDir};

fn request(writer: &mut UnixStream, reader: &mut BufReader<UnixStream>, id: u64, root: &Path) -> Value {
    writeln!(writer, "{}", json!({
        "jsonrpc": "2.0", "id": id, "method": "ccting/cliCommand",
        "params": {"command": "callers", "args": ["missing_symbol", "--json"],
            "launchDir": root, "start": root,
            "glyphs": {"unicode": false, "colors": false, "clackUnicode": false}}
    })).unwrap();
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let reply: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(reply["id"], id, "{reply}");
    assert_eq!(reply["result"]["exitCode"], 0, "{reply}");
    serde_json::from_str(reply["result"]["stdout"].as_str().unwrap()).unwrap()
}

fn incomplete(answer: &Value) -> bool {
    answer["completeness"]["reasons"].as_array().unwrap().iter()
        .any(|reason| reason["kind"] == "incomplete-index")
}

#[cfg(unix)]
pub(crate) fn zit_cli_command_first_open_queues_one_catch_up() {
    let temp = TempDir::new("cli-first-open");
    let repo = init_repo(&temp.path.join("repo"));
    let state = temp.path.join("state");
    std::fs::create_dir_all(&state).unwrap();
    let store = Store::open_writer(&database_path(&repo)).unwrap();
    let files = [::shared_model::FileRecord {
        path: "src/app/main.ts".into(),
        content_hash: "old-hash".into(),
        language: ::shared_model::Language::Typescript,
        size: 20,
        modified_at: 1,
        indexed_at: 1,
        node_count: 0,
        errors: None,
        generated: Some(false),
    }];
    store.write_batch(&StoreBatch { files: &files, ..StoreBatch::default() }).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Unrecorded);
    assert_eq!(store.write_count().unwrap(), 0);
    store.close().unwrap();

    let holder = crate::process::ManagedChild(Command::new("sleep").arg("600").spawn().unwrap());
    let lock_path = writer_pid_path(&repo, WRITER_LOCK_FILE);
    std::fs::write(&lock_path, format!("{}\n", serde_json::to_string(&WriterLockInfo {
        pid: holder.0.id(),
        mode: "test".into(),
        started_at: now_ms(),
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    }).unwrap())).unwrap();

    let launcher = Path::new(env!("CARGO_BIN_EXE_ccting-accept-builder"));
    let _state_guard = crate::process::State::new(&state);
    let builder = Arc::new(BuilderOnDemand::new(launcher, &state));
    let running = crate::running_builder::RunningBuilder(builder.clone());
    let releaser = builder.clone();
    let projects = OpenProjects::new(Arc::new(::tool_support_project::open_indexed_project), None)
        .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| releaser.release(root)));
    let engine = Engine::new(::cli_registry::tool_registry(), projects).with_builder(builder.clone());
    let daemon = crate::process::RunningDaemon(Daemon::start(&ServerPaths::for_state_dir(&::server_host_proxy::daemon::TING, &state).unwrap(), engine, "test", None).unwrap());
    let mut writer = UnixStream::connect(&daemon.0.socket_path).unwrap();
    writer.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
    let mut reader = BufReader::new(writer.try_clone().unwrap());
    let mut hello = String::new();
    reader.read_line(&mut hello).unwrap();
    writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "control": 1})).unwrap();

    let catch_up = format!(" job end catch-up {} ok", repo.display());
    let count = || std::fs::read_to_string(state.join("builder.log")).unwrap_or_default()
        .lines().filter(|line| line.ends_with(&catch_up)).count();
    let first = request(&mut writer, &mut reader, 1, &repo);
    // A live process (`sleep`) owns `writer.pid`, so the builder holds the root as foreign and queues no catch-up:
    // the first answer always reports an incomplete index, with no race against a catch-up end line.
    assert!(incomplete(&first), "first answer: {first}");
    assert_eq!(count(), 0, "catch-up must wait for the foreign writer");
    // The record goes before its process, so the builder never sees a dead holder whose file it would replace.
    let released = ::shared_text::iso_utc(now_ms() as i64);
    std::fs::remove_file(&lock_path).unwrap();
    drop(holder);
    let deadline = Instant::now() + Duration::from_secs(60);
    while count() == 0 {
        assert!(Instant::now() < deadline, "first-open catch-up did not finish");
        // Poll the builder's catch-up end record; the deadline only guards a hang.
        std::thread::sleep(Duration::from_millis(25));
    }
    let second = request(&mut writer, &mut reader, 2, &repo);
    assert!(!incomplete(&second), "second answer: {second}");
    drop(writer);
    drop(reader);
    drop(daemon);
    drop(running);
    assert_eq!(count(), 1, "two CLI requests must queue one catch-up");
    // The builder stamps each job line with `iso_utc` too, a fixed-width form, so text order is time order: the one
    // catch-up did not start before `released`, taken just before the lock record was removed. This shows only that
    // start; the hold (no catch-up queued while the holder lives) is what keeps the first-answer check race-free.
    let log = std::fs::read_to_string(state.join("builder.log")).unwrap();
    let start = format!(" job start catch-up {}", repo.display());
    let starts: Vec<&str> = log.lines().filter(|line| line.ends_with(&start)).collect();
    assert_eq!(starts.len(), 1, "{log}");
    assert!(starts[0].split(' ').next().unwrap() >= released.as_str(), "started before {released}: {log}");
}

/// Milliseconds since the epoch, the clock the builder's log stamps are formatted from.
fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis().try_into().unwrap()
}
