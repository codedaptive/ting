// codechi:test zit

use std::time::Duration;

use ::builder::{registry::ProjectKind, QueuePlace};
use ::store::{location::database_path, Store};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{builder_log, client_options, wait_until, BUILDER_NO_WATCH};
use crate::support::{git, temp_tree, write};
use crate::test_client::TestClient;

fn cancelled_init(queued: bool) -> WatchSyncError {
    let tree = temp_tree("cancelled-init-message");
    let base = tree.root.join("base");
    let root = tree.root.join("root");
    let state = tree.root.join("state");
    write(&base, "a.rs", "pub fn base() {}\n");
    git(&base, &["init", "-q"]);
    git(&base, &["add", "."]);
    git(&base, &["commit", "-q", "-m", "base"]);
    git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
    let base = std::fs::canonicalize(base).unwrap();
    let root = std::fs::canonicalize(root).unwrap();
    let vcs = ::repo_state::GitVcs::default();
    let store = Store::open_writer(&database_path(&base)).unwrap();
    let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
    assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    store.close().unwrap();

    let gate = tree.root.join("gate");
    let mut options = client_options(&state, Duration::from_secs(60));
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options.envs.push(("CCTING_BUILDER_PROCESS_TEST_JOB_GATE".into(), gate.clone().into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    let base = base.to_str().unwrap();
    let root = root.to_str().unwrap();
    std::thread::scope(|scope| {
        if queued {
            scope.spawn(|| { let _ = client.index_in(base, None, false); });
            let started = wait_until(|| builder_log(&state).iter().any(|line|
                line.ends_with(&format!(" job start cold-build {base}"))));
            if !started { std::fs::write(&gate, "").unwrap(); }
            assert!(started);
        }
        let init = scope.spawn(|| client.init_in(root, None));
        let ready = wait_until(|| {
            if queued {
                matches!(client.queue_place_in(root, None), Ok(QueuePlace::Queued { .. }))
            } else {
                builder_log(&state).iter().any(|line| line.ends_with(&format!(" job start cold-build {root}")))
            }
        });
        if !ready { std::fs::write(&gate, "").unwrap(); }
        assert!(ready);
        let registered = client.register(root, base, ProjectKind::Overlay);
        std::fs::write(&gate, "").unwrap();
        registered.unwrap();
        init.join().unwrap().unwrap_err()
    })
}

#[test]
fn zit_cancelled_init_says_cancelled_when_queued() {
    let error = cancelled_init(true);
    assert!(matches!(&error, WatchSyncError::NotHeld(message) if message.contains("cancelled")), "{error:?}");
}

#[test]
fn zit_cancelled_init_says_cancelled_when_running() {
    let error = cancelled_init(false);
    assert!(matches!(&error, WatchSyncError::NotHeld(message) if message.contains("cancelled")), "{error:?}");
}
