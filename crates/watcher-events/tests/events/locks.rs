use super::*;

#[test]
fn a_git_operation_holds_the_burst_until_its_lock_is_gone() {
    for (name, linked) in [("index.lock", false), ("HEAD.lock", false), ("index.lock", true)] {
        let root = &TempDir::new("tick-git").path;
        let git = root.join(if linked { "git-target" } else { ".git" });
        std::fs::create_dir(&git).unwrap();
        if linked {
            // The gitdir target can start on the following line.
            std::fs::write(root.join(".git"), format!("gitdir:\n{}\n", git.display())).unwrap();
        }
        std::fs::write(git.join(name), "").unwrap();
        std::fs::write(root.join("a.rs"), "").unwrap();
        let (mut state, emitted) = state_for(root, MS(500));
        let t0 = Instant::now();
        change(&mut state, root, "a.rs", false, t0);
        state.tick(t0 + MS(300));
        assert_eq!(state.next_deadline(), Some(t0 + MS(800)));
        state.tick(t0 + MS(800));
        assert!(emitted.lock().unwrap().is_empty());
        assert_eq!(state.next_deadline(), Some(t0 + MS(1300)));
        std::fs::remove_file(git.join(name)).unwrap();
        state.tick(t0 + MS(1300));
        let expected = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
        assert_eq!(*emitted.lock().unwrap(), [expected]);
        assert_eq!(state.next_deadline(), None);
        state.tick(t0 + MS(1800));
        assert_eq!(emitted.lock().unwrap().len(), 1);
    }
}

#[test]
fn an_empty_gitdir_pointer_does_not_hold_a_root_lock() {
    let root = &TempDir::new("tick-empty-gitdir").path;
    std::fs::write(root.join(".git"), "gitdir:   \n").unwrap();
    std::fs::write(root.join("index.lock"), "").unwrap();
    std::fs::write(root.join("a.rs"), "").unwrap();
    let (mut state, emitted) = state_for(root, MS(500));
    let t0 = Instant::now();
    change(&mut state, root, "a.rs", false, t0);
    state.tick(t0 + MS(300));
    assert_eq!(emitted.lock().unwrap().clone(), vec![ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() }]);
    assert_eq!(state.next_deadline(), None);
}

#[test]
fn a_lock_left_behind_holds_the_burst_at_most_a_minute() {
    let root = &TempDir::new("tick-stale-lock").path;
    std::fs::create_dir(root.join(".git")).unwrap();
    std::fs::write(root.join(".git/index.lock"), "").unwrap();
    let (mut state, emitted) = state_for(root, MS(500));
    let t0 = Instant::now();
    change(&mut state, root, "a.rs", false, t0);
    state.tick(t0 + MS(300));
    state.tick(t0 + MS(30_000));
    assert!(emitted.lock().unwrap().is_empty());
    assert_eq!(state.next_deadline(), Some(t0 + MS(30_500)));
    state.tick(t0 + MS(60_300));
    assert_eq!(emitted.lock().unwrap().len(), 1, "a crashed git's lock does not hold changes forever");
    // A later burst under the same leftover lock is not held another minute.
    change(&mut state, root, "b.rs", false, t0 + MS(61_000));
    state.tick(t0 + MS(61_300));
    assert_eq!(emitted.lock().unwrap().len(), 2);
    // Once an emission finds no lock, the next git operation gets a full hold again.
    std::fs::remove_file(root.join(".git/index.lock")).unwrap();
    change(&mut state, root, "c.rs", false, t0 + MS(62_000));
    state.tick(t0 + MS(62_300));
    assert_eq!(emitted.lock().unwrap().len(), 3);
    std::fs::write(root.join(".git/index.lock"), "").unwrap();
    change(&mut state, root, "d.rs", false, t0 + MS(63_000));
    state.tick(t0 + MS(63_300));
    assert_eq!(emitted.lock().unwrap().len(), 3, "held for the new operation");
}
