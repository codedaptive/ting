use super::*;
use notify::event::{AccessKind, AccessMode, Flag};

#[test]
fn a_burst_is_emitted_once_after_it_goes_quiet() {
    let root = &TempDir::new("tick-burst").path;
    for f in ["a.rs", "b.rs", "c.rs"] {
        std::fs::write(root.join(f), "").unwrap();
    }
    let (mut state, emitted) = state_for(root, MS(1000));
    let t0 = Instant::now();
    change(&mut state, root, "a.rs", true, t0);
    change(&mut state, root, "b.rs", false, t0 + MS(200));
    change(&mut state, root, "c.rs", false, t0 + MS(250));
    state.tick(t0 + MS(600));
    assert!(emitted.lock().unwrap().is_empty(), "three paths keep the full window, re-armed by the last event");
    state.tick(t0 + MS(1250));
    let sets = emitted.lock().unwrap().clone();
    let expected = ChangeSet { added: vec!["a.rs".into()], changed: vec!["b.rs".into(), "c.rs".into()], ..ChangeSet::default() };
    assert_eq!(sets, vec![expected]);
    state.tick(t0 + MS(5000));
    assert_eq!(emitted.lock().unwrap().len(), 1);
}


#[test]
fn reads_and_unchanged_metadata_are_silent_but_every_write_is_seen_before_debounce() {
    let root = &TempDir::new("events-access").path;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    let options = WatchOptions {
        on_seen: Some(Arc::new(move |path| log.lock().unwrap().push(path.to_owned()))),
        is_unchanged: Some(Arc::new(|path| path == "read.rs")),
        ..Default::default()
    };
    let (mut state, emitted, _) = start(root, options, false, 100);
    let now = Instant::now();
    for kind in [AccessKind::Read, AccessKind::Close(AccessMode::Read)] {
        state.handle_event(event(EventKind::Access(kind), &[root.join("a.rs")]), now);
    }
    change(&mut state, root, "read.rs", false, now);
    assert!(state.next_deadline().is_none());
    let close = EventKind::Access(AccessKind::Close(AccessMode::Write));
    state.handle_event(event(close, &[root.join("a.rs")]), now);
    state.handle_event(event(EventKind::Create(CreateKind::File), &[root.join("a.rs"), root.join("b.rs")]), now);
    assert_eq!(*seen.lock().unwrap(), ["a.rs", "a.rs", "b.rs"]);
    assert!(emitted.lock().unwrap().is_empty());
    for name in ["a.rs","b.rs"] { std::fs::write(root.join(name), "").unwrap(); }
    state.tick(now + MS(300));
    let sets = emitted.lock().unwrap();
    assert_eq!(sets[0].added, ["b.rs"]);
    assert_eq!(sets[0].changed, ["a.rs"]);
}

#[test]
fn overflow_refreshes_the_tree_once_and_emits_a_rescan_without_paths() {
    let root = &TempDir::new("overflow").path;
    let (mut state, emitted) = state_for(root, MS(500));
    let now = Instant::now();
    for at in [now, now + MS(40)] {
        state.handle_event(Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)), at);
    }
    assert_eq!(state.next_deadline(), Some(now + MS(50)));
    state.tick(now + MS(50));
    assert_eq!(state.next_deadline(), Some(now + MS(350)));
    state.tick(now + MS(350));
    assert_eq!(*emitted.lock().unwrap(), [ChangeSet { full_rescan:true, ..Default::default() }]);
    assert!(state.next_deadline().is_none());
}

#[test]
fn only_a_missing_non_source_path_can_signal_a_removed_tree() {
    let root = &TempDir::new("event-nonsource").path;
    let (mut state, emitted) = state_for(root, MS(500));
    let now = Instant::now();
    std::fs::write(root.join("notes.txt"), "").unwrap();
    for rel in ["notes.txt", "node_modules/x/a.js", ".git/objects/ab/cd", ".ccting/x.rs"] {
        change(&mut state, root, rel, false, now);
    }
    state.handle_event(event(EventKind::Any, &[root.parent().unwrap().join("outside.rs")]), now);
    assert!(state.next_deadline().is_none());
    change(&mut state, root, "src/old-module", false, now);
    state.tick(now + MS(300));
    assert_eq!(*emitted.lock().unwrap(), [ChangeSet { full_rescan: true, ..Default::default() }]);
}
