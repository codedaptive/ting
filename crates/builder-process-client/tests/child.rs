#[path = "child/peer.rs"]
mod peer;
use peer::options;

use builder_process_client::BuilderClient;
use builder_protocol::{EnsureOutcome, InitAnswer, SeedOutcome};
use shared::test_support::TempDir;
use std::{
    sync::{mpsc, Arc},
    time::Duration,
};
use watch_sync_errors::WatchSyncError;

#[test]
fn restart_replays_held_roots_and_builds_with_their_original_folder_and_anchor() {
    let mut opts = options("restart");
    let dir = TempDir::new("restart");
    opts.envs.push(("STAGE".into(), dir.join("started").into_os_string()));
    let (tx, rx) = mpsc::channel();
    opts.log = Arc::new(move |line| {
        if line.contains("replayed") {
            let _ = tx.send(line.to_string());
        }
    });
    let client = BuilderClient::start(opts);
    assert!(matches!(client.ensure_in("/held/src", None, Some("alt")), EnsureOutcome::Ready { .. }));
    assert!(matches!(
        client.ensure_in("/building/src", Some("/anchor"), Some("other")),
        EnsureOutcome::Building { .. }
    ));
    assert!(matches!(client.sync_result("/held"), Err(WatchSyncError::Failed(_))));
    let logs = [rx.recv_timeout(Duration::from_secs(15)).unwrap(), rx.recv_timeout(Duration::from_secs(15)).unwrap()];
    assert!(logs.iter().any(|l| l.contains("held-replayed")));
    assert!(logs.iter().any(|l| l.contains("build-replayed")));
    client.stop();
    assert!(client.pid().is_none());
}

#[test]
fn release_forgets_only_the_selected_folders_freshness_including_a_late_push() {
    let client = BuilderClient::start(options("release"));
    client.ensure_in("/r", None, Some("alt"));
    assert_eq!(client.freshness_in("/r", Some("alt")).unwrap().pending_files, ["a.rs"]);
    client.release_in("/r", Some("alt"));
    assert!(client.freshness_in("/r", Some("alt")).is_none());
    assert!(client.freshness("/r").unwrap().pending_files.is_empty());
}

#[test]
fn progress_is_delivered_in_order_only_to_the_request_that_owns_it() {
    let client = BuilderClient::start(options("progress"));
    let mut events = Vec::new();
    let answer = client.init_in_with_progress("/r", None, &mut |event| events.push(event.current));
    assert!(matches!(answer, Ok(InitAnswer::Built { schemaless_rebuilt: false, .. })));
    assert_eq!(events, [1, 3]);
}

#[test]
fn sync_distinguishes_contention_a_missing_hold_and_a_generic_failure() {
    let client = BuilderClient::start(options("errors"));
    for expected in [
        WatchSyncError::LockUnavailable("details".into()),
        WatchSyncError::NotHeld("details".into()),
        WatchSyncError::Failed("details".into()),
    ] {
        assert_eq!(client.sync_result("/r"), Err(expected));
    }
}

#[test]
fn invalid_success_payloads_cannot_confirm_seed_cleanup_or_removal() {
    let client = BuilderClient::start(options("invalid"));
    assert!(matches!(client.seed_worktree_in("/r", None), SeedOutcome::Failed { .. }));
    assert!(client.clean_up_queue().is_err());
    assert!(client.remove_index("/r").is_err());
}

#[test]
fn a_silent_builder_cannot_hold_ensure_or_cleanup_open_forever() {
    let mut opts = options("silent");
    opts.timings.ensure_timeout = Duration::from_millis(30);
    let client = BuilderClient::start(opts);
    assert!(matches!(client.ensure("/r", None), EnsureOutcome::NoIndex { .. }));
    assert!(client.clean_up_queue().unwrap_err().message().contains("within"));
}

#[test]
fn quick_failures_double_the_wait_up_to_the_maximum() {
    use builder_process_client::{restart_delays, BuilderClientTimings};
    let ms = Duration::from_millis;
    let delays = restart_delays(&BuilderClientTimings::default(), &[ms(50); 7]);
    assert_eq!(delays, [200, 400, 800, 1600, 3200, 5000, 5000].map(ms));
}
