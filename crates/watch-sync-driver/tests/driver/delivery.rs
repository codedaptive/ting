use super::*;

#[test]
fn push_changes_keeps_named_paths_pending_until_the_covering_sync_commits() {
    let root = &TempDir::new("push-changes-pending").path;
    let (mut runner, calls, _) = scripted(vec![], None);
    let (entered, syncing) = mpsc::channel();
    let (commit, released) = mpsc::channel();
    let mut released = Some(released);
    let gated: SyncRunner = Box::new(move |changes, scope| {
        assert!(scope.is_some());
        if let Some(released) = released.take() {
            entered.send(()).unwrap();
            released.recv_timeout(WAIT).unwrap();
        }
        runner(changes, scope)
    });
    let (sync, _) = started(root, gated);

    sync.push_changes(ChangeSet {
        added: vec!["added.rs".into()],
        changed: vec!["changed.rs".into()],
        removed: vec!["removed.rs".into()],
        ..ChangeSet::default()
    });
    syncing.recv_timeout(WAIT).unwrap();
    assert_eq!(sync.pending_files().iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["added.rs", "changed.rs", "removed.rs"]);
    commit.send(()).unwrap();
    assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["added.rs", "changed.rs", "removed.rs"]));

    // The next runner call starts only after finish has cleared the first sync's covered paths.
    sync.push_changes(changed(&["next.rs"]));
    assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["next.rs"]));
    assert!(sync.pending_files().iter().all(|p| p.path == "next.rs"), "{:?}", sync.pending_files());
}

#[test]
fn push_changes_uses_a_full_rescan_only_above_five_hundred_paths() {
    for count in [501, 500] {
        let root = &TempDir::new(&format!("push-changes-ceiling-{count}")).path;
        let (runner, calls, _) = scripted(vec![], None);
        let (sync, _) = started(root, runner);
        let changes = ChangeSet { changed: (0..count).map(|n| format!("src/{n:03}.rs")).collect(), ..ChangeSet::default() };
        sync.push_changes(changes.clone());
        assert_eq!(calls.recv_timeout(WAIT).unwrap(), if count > 500 { rescan() } else { changes });
    }
}


#[test]
fn changes_received_during_a_sync_are_drained_into_one_follow_up() {
    let root = &TempDir::new("driver-coalesce").path;
    let (entered, calls) = mpsc::channel();
    let (release, wait) = mpsc::channel();
    let mut first = true;
    let runner: SyncRunner = Box::new(move |changes, _| {
        entered.send(changes.clone()).unwrap();
        if first {
            first = false;
            wait.recv_timeout(WAIT).unwrap();
        }
        Ok(synced())
    });
    let (sync, _) = started(root, runner);
    sync.push_changes(changed(&["first.rs"]));
    assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["first.rs"]));
    sync.push_changes(changed(&["z.rs"]));
    sync.push_changes(changed(&["a.rs","z.rs"]));
    release.send(()).unwrap();
    assert_eq!(calls.recv_timeout(WAIT).unwrap(), changed(&["a.rs", "z.rs"]));
}
