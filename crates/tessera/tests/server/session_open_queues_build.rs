// codechi:test zit
#![cfg(unix)]

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::index::{index_repo, IndexOptions, NoSearchSink};
use ::repo_state::GitVcs;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::{LayerState, QueuePlace};
use ::server_host::builder::{BuilderOnDemand, ProjectBuilder};
use ::server_host::daemon::{Daemon, ServerPaths};
use ::server_host::engine::Engine;
use ::store::{location::database_path, IndexCompletion, Store};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::fixture::{git, init_repo, TempDir};

struct ServerGuard {
    builder: Arc<BuilderOnDemand>,
    daemon: Daemon,
}

impl Drop for ServerGuard {
    fn drop(&mut self) {
        self.builder.stop();
        self.daemon.stop();
    }
}

#[test]
fn zit_session_open_queues_build_but_control_status_does_not() {
    for (case, kind, control) in [
        ("status-no-build", ProjectKind::Overlay, true),
        ("overlay-session-open", ProjectKind::Overlay, false),
        ("index-session-open", ProjectKind::Index, false),
    ] {
        let temp = TempDir::new(case);
        let base = init_repo(&temp.path.join("base"));
        let vcs = GitVcs::default();
        let store = Store::open_writer(&database_path(&base)).unwrap();
        let options = IndexOptions { git: Some(&vcs), threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&base, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        drop(store);
        let root = temp.path.join("overlay");
        git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
        let state = temp.path.join("state");
        register_project_over(&state, &root, &RegisterOptions {
            base: Some(base.to_str().unwrap().into()),
            kind: Some(kind),
            ..RegisterOptions::default()
        }, &vcs).unwrap();
        let builder = Arc::new(BuilderOnDemand::new(std::path::Path::new(env!("CARGO_BIN_EXE_ccting")), &state));
        let projects = OpenProjects::new(Arc::new(::tool_support::project::open_indexed_project), None);
        let engine = Engine::new(::cli::registry::tool_registry(), projects).with_builder(builder.clone());
        let daemon = Daemon::start(&ServerPaths::for_state_dir(&state).unwrap(), engine, "test", None).unwrap();
        let server = ServerGuard { builder, daemon };
        let mut writer = UnixStream::connect(&server.daemon.socket_path).unwrap();
        writer.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        let mut reader = BufReader::new(writer.try_clone().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        if control {
            writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "control": 1})).unwrap();
            writeln!(writer, "{}", json!({"jsonrpc":"2.0", "id":1, "method":"ccting/cliCommand",
                "params":{"command":"status", "args":["--json"], "launchDir":root, "start":root,
                    "glyphs":{"unicode":false, "colors":false, "clackUnicode":false}}})).unwrap();
        } else {
            writeln!(writer, "{}", json!({"ccting_client": 1, "pid": std::process::id(), "launchDir":root})).unwrap();
            writeln!(writer, "{}", json!({"jsonrpc":"2.0", "id":1, "method":"initialize",
                "params":{"protocolVersion":"2025-11-25", "capabilities":{}, "clientInfo":{"name":"test", "version":"0"}}})).unwrap();
        }
        line.clear();
        reader.read_line(&mut line).unwrap();
        let reply: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], 1, "{reply}");
        assert!(reply.get("result").is_some(), "{reply}");
        if control {
            assert_eq!(reply["result"]["exitCode"], 0, "{reply}");
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                assert!(matches!(server.builder.queue_place_in(&root, None), Some(QueuePlace::NotQueued)), "{case}");
                assert!(!database_path(&root).exists(), "{case}: status built the overlay");
                if Instant::now() >= deadline {
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
        } else {
            let deadline = Instant::now() + Duration::from_secs(30);
            loop {
                let place = server.builder.queue_place_in(&root, None);
                let built = match kind {
                    ProjectKind::Overlay => matches!(server.builder.layer_state_in(&root, None), Some(LayerState::Built)),
                    ProjectKind::Index => matches!(place, Some(QueuePlace::NotQueued))
                        && Store::open_reader(&database_path(&root))
                            .and_then(|store| store.own_completion())
                            .is_ok_and(|completion| completion == IndexCompletion::Complete),
                };
                if matches!(place, Some(QueuePlace::Queued { .. } | QueuePlace::Running)) || built {
                    break;
                }
                assert!(Instant::now() < deadline, "{case}: session open never queued or built {}: {place:?}", root.display());
                std::thread::sleep(Duration::from_millis(25));
            }
        }
    }
}
