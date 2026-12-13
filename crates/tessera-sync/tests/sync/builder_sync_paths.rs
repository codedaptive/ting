//! Named-path sync through a real builder process, including scope refusals and a foreign writer.

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use ::builder_protocol::EnsureOutcome;
use ::tool_protocol::{PathsSync, RefusalReason, RefusedPath};
use ::builder_process_client::{BuilderClient, BuilderClientOptions};
use ::source_files_validation::PROJECT_CONFIG_FILENAME;
use ::store_location::database_path;
use ::store_handle::Store;
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{
    builder_log, client_options, force_kill, index, wait_until, writer_pid, BUILDER_NO_WATCH, LIMIT,
};
use crate::builder_service_support::OtherBuilder;
use crate::support::{snapshot, temp_tree, write};
use crate::test_client::TestClient;

// Disable the watcher where its own sync would race exact counts, job assertions or the rows of an edited file the
// request does not name.
fn unwatched(state: &Path) -> BuilderClientOptions {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options
}

fn held(client: &BuilderClient, root: &str) {
    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.to_string() });
    client.caught_up(root);
}

fn sync(client: &BuilderClient, root: &str, paths: &[String]) -> Result<PathsSync, WatchSyncError> {
    let pid = client.pid().unwrap();
    let (cancel, cancelled) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        if matches!(cancelled.recv_timeout(Duration::from_secs(600)), Err(mpsc::RecvTimeoutError::Timeout)) {
            force_kill(pid);
            true
        } else {
            false
        }
    });
    let result = client.sync_paths(root, paths);
    drop(cancel);
    assert!(!watchdog.join().unwrap(), "the named-path request exceeded its hang guard");
    result
}

#[test]
#[cfg(unix)]
fn zit_refused_paths_leave_the_store_unchanged() {
    let tree = temp_tree("builder-sync-paths-refused");
    let (repo, state) = (tree.root.join("repo"), tree.root.join("state"));
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    write(&repo, "ignored/skip.rs", "pub fn skip() {}\n");
    write(&repo, PROJECT_CONFIG_FILENAME, r#"{"exclude":["ignored/"]}"#);
    write(&repo, "README.txt", "not source\n");
    write(&tree.root, "outside.rs", "pub fn outside() {}\n");
    std::os::unix::fs::symlink(tree.root.join("outside.rs"), repo.join("src/escape.rs")).unwrap();
    std::os::unix::fs::symlink(tree.root.join("missing.rs"), repo.join("src/dangling.rs")).unwrap();
    index(&repo);
    let root = repo.to_string_lossy().into_owned();
    let guard = TestClient::start(unwatched(&state));
    let client = guard.client.as_ref().unwrap();
    held(client, &root);
    let before = snapshot(&Store::open_reader(&database_path(&repo)).unwrap());
    let cases = [
        ("/abs/path.rs", RefusalReason::OutsideRoot),
        ("../outside.rs", RefusalReason::OutsideRoot),
        ("src/escape.rs", RefusalReason::OutsideRoot),
        ("src/dangling.rs", RefusalReason::OutsideRoot),
        ("ignored/skip.rs", RefusalReason::Ignored),
        ("README.txt", RefusalReason::NotIndexable),
    ];
    let paths = cases.iter().map(|(path, _)| (*path).to_string()).collect::<Vec<_>>();
    let refused = cases.into_iter().map(|(path, reason)| RefusedPath { path: path.into(), reason }).collect();

    write(&repo, "src/a.rs", "pub fn changed_a_body() {}\n");
    assert_eq!(sync(client, &root, &paths), Ok(PathsSync { accepted: vec![], refused, changed: 0 }));
    assert_eq!(snapshot(&Store::open_reader(&database_path(&repo)).unwrap()), before);
    assert!(!builder_log(&state).iter().any(|line| line.contains(" job start watch-sync ")));
}

mod edits;

pub(crate) fn cases(cases: &mut crate::Cases) {
    edits::cases(cases);
}
