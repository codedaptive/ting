use super::*;

#[test]
fn only_exhaustion_degrades_on_backend_creation_or_root_registration() {
    for recursive in [true, false] {
        let root = &TempDir::new("watch-refused").path;
        let (mut state, _, _) = start(root, WatchOptions::default(), recursive, 100);
        let (watch, _) = fake_watcher(|_| Some(notify::Error::generic("permission denied")));
        assert!(matches!(state.install(Ok(watch)), Err(WatchStartError::Failed(_))));

        let (mut state, _, status) = start(root, WatchOptions::default(), recursive, 100);
        let (watch, _) = fake_watcher(|_| Some(os_error(if cfg!(windows) {4} else {24})));
        let Err(WatchStartError::Degraded(reason)) = state.install(Ok(watch)) else { panic!("expected exhaustion") };
        assert!(reason.contains("limit exhausted"));
        assert_eq!(*status.degraded.lock().unwrap(), Some(reason));
    }

    let root = &TempDir::new("create-failed").path;
    for error in [notify::Error::path_not_found(), os_error(13)] {
        let (mut state, _) = state_for(root, MS(500));
        let text = error.to_string();
        assert_eq!(state.install(Err(error)), Err(WatchStartError::Failed(text)));
        assert!(!state.is_stopped());
    }
    let (mut state, _) = state_for(root, MS(500));
    let error = notify::Error::io(std::io::Error::other("Too many open files"));
    assert!(matches!(state.install(Err(error)), Err(WatchStartError::Degraded(_))));
}

#[test]
fn exhaustion_closes_the_watch_drops_the_burst_and_reports_the_first_reason_once() {
    let root = &TempDir::new("watch-exhausted").path;
    let reasons = Arc::new(Mutex::new(Vec::new()));
    let sink = reasons.clone();
    let options = WatchOptions {
        on_degraded: Some(Arc::new(move |r| sink.lock().unwrap().push(r.to_string()))),
        ..Default::default()
    };
    let (mut state, emitted, status) = start(root, options, false, 100);
    let (watch, log) = fake_watcher(|_| None);
    state.install(Ok(watch)).unwrap();
    let now = Instant::now();
    change(&mut state, root, "a.rs", false, now);
    state.handle_event(Err(notify::Error::generic("EMFILE")), now);
    state.handle_event(Err(notify::Error::generic("ENFILE")), now);
    state.tick(now + MS(5000));
    assert!(state.is_stopped() && state.next_deadline().is_none());
    assert!(emitted.lock().unwrap().is_empty());
    assert_eq!(Arc::strong_count(&log), 1, "backend dropped");
    let reason = status.degraded.lock().unwrap().clone().unwrap();
    assert!(reason.contains(&format!("Run `{} sync`", shared::PROGRAM_NAME)));
    assert_eq!(*reasons.lock().unwrap(), [reason]);
}

#[test]
fn one_unreadable_folder_is_skipped_but_descriptor_exhaustion_ends_installation() {
    let root = &TempDir::new("watch-subfolders").path;
    for name in ["denied", "other"] {std::fs::create_dir(root.join(name)).unwrap();}
    let (mut state, _) = state_for(root, MS(500));
    let (watch, log) = fake_watcher(|p| p.ends_with("denied").then(|| os_error(13)));
    state.install(Ok(watch)).unwrap();
    assert_eq!(log.lock().unwrap().len(), 2);
    let (mut state, _) = state_for(root, MS(500));
    let (watch, _) = fake_watcher(|p| p.ends_with("other").then(|| os_error(if cfg!(windows) {4} else {23})));
    assert!(matches!(state.install(Ok(watch)), Err(WatchStartError::Degraded(_))));
}

#[test]
fn inotify_limit_stops_adding_watches_without_disabling_existing_ones() {
    let root = &TempDir::new("watch-limit").path;
    for name in ["a", "full", "later"] {std::fs::create_dir(root.join(name)).unwrap();}
    let (mut state, _) = state_for(root, MS(500));
    let (watch, log) = fake_watcher(|p| p.ends_with("full").then(|| notify::Error::new(notify::ErrorKind::MaxFilesWatch)));
    state.install(Ok(watch)).unwrap();
    assert_eq!(log.lock().unwrap().len(), 2);
    let now = Instant::now();
    change(&mut state, root, "a", false, now);
    let error = notify::Error::new(notify::ErrorKind::MaxFilesWatch).add_path(root.join("a"));
    state.handle_event(Err(error), now);
    assert_eq!(state.next_deadline(), None, "closing a watch cancels its gone check");
    state.handle_event(Err(notify::Error::generic("gone").add_path(root.to_path_buf())), now);
    assert!(!state.is_stopped());
    assert_eq!(log.lock().unwrap().iter().filter(|l| l.starts_with("unwatch")).count(), 2);
}

#[test]
fn enospc_limits_new_watches_only_on_linux() {
    let root = &TempDir::new("watch-enospc").path;
    let (mut state, _) = state_for(root, MS(500));
    let (watch, log) = fake_watcher(|_| None);
    state.install(Ok(watch)).unwrap();
    let now = Instant::now();
    state.handle_event(Err(os_error(28)), now);
    std::fs::create_dir(root.join("new")).unwrap();
    change(&mut state, root, "new", true, now);
    state.tick(now + MS(50));
    assert_eq!(log.lock().unwrap().len(), if cfg!(target_os="linux") {1} else {2});
    assert!(!state.is_stopped());
}
