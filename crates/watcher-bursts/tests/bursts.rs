use watcher_bursts::PendingSet;
use watcher_bursts::ChangeSet;
use shared::test_support::TempDir;

#[test]
fn classifies_by_the_first_event_and_what_is_on_disk_now() {
    let root = &TempDir::new("pending-take").path;
    std::fs::write(root.join("new.rs"), "").unwrap();
    std::fs::write(root.join("edited.rs"), "").unwrap();
    let mut pending = PendingSet::default();
    pending.record("new.rs", true);
    pending.record("edited.rs", false);
    pending.record("new.rs", false);
    pending.record("edited.rs", true);
    // Created and gone again: removed all the same, since macOS can mark a plain deletion as a create too.
    pending.record("fleeting.rs", true);
    pending.record("deleted.rs", false);
    assert_eq!(pending.path_count(), 4);
    let set = pending.take(root);
    assert_eq!(
        set,
        ChangeSet {
            added: vec!["new.rs".into()],
            changed: vec!["edited.rs".into()],
            removed: vec!["deleted.rs".into(), "fleeting.rs".into()],
            full_rescan: false
        }
    );
}

#[cfg(unix)]
#[test]
fn a_link_to_nothing_is_removed_as_discovery_skips_it() {
    let root = &TempDir::new("pending-take-dangling").path;
    std::fs::write(root.join("target.rs"), "").unwrap();
    std::os::unix::fs::symlink(root.join("target.rs"), root.join("link.rs")).unwrap();
    let mut pending = PendingSet::default();
    pending.record("link.rs", false);
    assert_eq!(pending.take(root).changed, ["link.rs"]);
    std::fs::remove_file(root.join("target.rs")).unwrap();
    pending.record("link.rs", false);
    assert_eq!(pending.take(root).removed, ["link.rs"]);
}

#[test]
fn starts_a_new_burst_and_carries_the_rescan_request_once() {
    let root = &TempDir::new("pending-take-reset").path;
    let mut pending = PendingSet::default();
    pending.request_rescan();
    pending.record("x.rs", false);
    assert!(pending.take(root).full_rescan);
    assert_eq!(pending.path_count(), 0);
    assert_eq!(pending.take(root), ChangeSet::default());
}
