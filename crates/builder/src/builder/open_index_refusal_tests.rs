// codechi:test zit
use super::builder_test_support::{default_key, idle_shared, repo};
use super::open_index_refusal::open_index_refusal;
use super::release_outcome::ReleaseOutcome;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn zit_open_index_refusal_orders_stopping_holders_and_release_outcomes() {
        let mut failed = Vec::new();
        for (name, stopping, holder, outcome) in [
            ("stopping", true, true, ReleaseOutcome::CloseFailed("disk I/O error".into())),
            ("named-holder", false, true, ReleaseOutcome::CloseFailed("disk I/O error".into())),
            ("close-failed", false, false, ReleaseOutcome::CloseFailed("disk I/O error".into())),
            ("still-open", false, false, ReleaseOutcome::StillOpen),
            ("waited-for-other", false, false, ReleaseOutcome::WaitedForOther),
            ("closed", false, false, ReleaseOutcome::Closed),
        ] {
            let result = std::panic::catch_unwind(|| {
                let root = repo(&format!("open-index-refusal-{name}"));
                let key = default_key(root.to_string_lossy());
                let (shared, _) = idle_shared(&format!("open-index-refusal-{name}"));
                let mut state = shared.lock();
                state.stopping = stopping;
                if holder {
                    let users = state.store_users.entry(key.clone()).or_default();
                    users.push("a sibling's seed read");
                    users.push("another reader");
                }
                let answer = open_index_refusal(&state, &key, &root, Some(&outcome));
                match name {
                    "stopping" => assert_eq!(answer, Some(WatchSyncError::Failed("the index builder is stopping".into()))),
                    "named-holder" => assert!(matches!(answer, Some(WatchSyncError::LockUnavailable(m))
                        if m.contains(&format!("PID {} (a sibling's seed read, another reader mode", std::process::id())))),
                    "close-failed" => assert!(matches!(answer, Some(WatchSyncError::Failed(m))
                        if m.contains(&format!("could not close the index of {}", root.display())) && m.contains("disk I/O error"))),
                    "still-open" => assert!(matches!(answer, Some(WatchSyncError::LockUnavailable(m))
                        if m.contains("an unrecorded handle") && m.contains(&format!("PID {}", std::process::id())))),
                    "waited-for-other" | "closed" => assert_eq!(answer, None),
                    _ => unreachable!(),
                }
            });
            if result.is_err() {
                failed.push(name);
            }
        }
        use super::super::store_use::{SYNC_HOLDER, WATCHER_HOLDER};
        for (name, holder, released, refused) in [
            ("before-sync", SYNC_HOLDER, false, false),
            ("before-watcher", WATCHER_HOLDER, false, false),
            ("before-sibling", "a sibling's seed read", false, true),
            ("after-sync", SYNC_HOLDER, true, true),
            ("after-watcher", WATCHER_HOLDER, true, true),
            ("after-sibling", "a sibling's seed read", true, true),
        ] {
            let result = std::panic::catch_unwind(|| {
                let root = repo(&format!("open-index-refusal-{name}"));
                let key = default_key(root.to_string_lossy());
                let (shared, _) = idle_shared(&format!("open-index-refusal-{name}"));
                let mut state = shared.lock();
                state.store_users.entry(key.clone()).or_default().push(holder);
                let outcome = ReleaseOutcome::Closed;
                let answer = open_index_refusal(&state, &key, &root, released.then_some(&outcome));
                if refused {
                    assert!(matches!(&answer, Some(WatchSyncError::LockUnavailable(m)) if m.contains(holder)),
                        "{name}: {answer:?}");
                } else {
                    assert_eq!(answer, None, "{name}");
                }
            });
            if result.is_err() {
                failed.push(name);
            }
        }
        assert!(failed.is_empty(), "failed rows: {failed:?}");
    }
}
