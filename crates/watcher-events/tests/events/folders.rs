use super::*;
use std::fs;

#[test]
fn recursive_and_per_folder_strategies_respect_their_watch_budgets() {
    let root = &TempDir::new("watch-budget").path;
    for name in ["a", "b", "c"] { fs::create_dir(root.join(name)).unwrap(); }
    for (recursive, cap, count) in [(true, 100, 1), (false, 100, 4), (false, 2, 2)] {
        let (mut state, _, _) = start(root, WatchOptions::default(), recursive, cap);
        let (watch, log) = fake_watcher(|_| None);
        state.install(Ok(watch)).unwrap();
        let now = Instant::now();
        change(&mut state, root, "a", false, now);
        state.tick(now + MS(200));
        assert!(state.next_deadline().is_none(), "known folder needs no refresh");
        assert_eq!(log.lock().unwrap().len(), count);
        let mode = if recursive { "Recursive" } else { "NonRecursive" };
        assert_eq!(log.lock().unwrap()[0], format!("watch {} {mode}", root.display()));
    }
}

#[test]
fn refresh_adds_new_folders_and_closes_stale_watches() {
    let root = &TempDir::new("refresh-tree").path;
    fs::create_dir(root.join("src")).unwrap();
    let (mut state, emitted) = state_for(root, MS(500));
    let (watch, log) = fake_watcher(|_| None);
    state.install(Ok(watch)).unwrap();
    fs::create_dir(root.join("lib")).unwrap();
    fs::remove_dir(root.join("src")).unwrap();
    let now = Instant::now();
    change(&mut state, root, "src", false, now);
    change(&mut state, root, "lib", true, now);
    state.tick(now + MS(50));
    let log = log.lock().unwrap();
    assert_eq!(log[2], format!("unwatch {}", root.join("src").display()));
    assert_eq!(log[3], format!("watch {} NonRecursive", root.join("lib").display()));
    state.tick(now + MS(350));
    assert!(emitted.lock().unwrap()[0].full_rescan);
}

#[test]
fn root_events_share_a_gone_check_and_a_missing_root_degrades() {
    let base = &TempDir::new("root-gone").path;
    let root = base.join("project");
    fs::create_dir(&root).unwrap();
    let (mut state, emitted, status) = start(&root, WatchOptions::default(), true, 100);
    let now = Instant::now();
    change(&mut state, &root, "", false, now);
    change(&mut state, &root, "", false, now + MS(40));
    assert_eq!(state.next_deadline(), Some(now + MS(50)));
    state.tick(now + MS(50));
    assert_eq!(state.next_deadline(), Some(now + MS(200)));
    fs::remove_dir(&root).unwrap();
    state.tick(now + MS(200));
    assert!(state.is_stopped());
    let reason = status.degraded.lock().unwrap().clone().unwrap();
    assert!(reason.contains("deleted or moved") && reason.contains(" sync`"));
    assert!(emitted.lock().unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn the_longest_link_maps_real_events_and_a_retarget_closes_the_old_watch() {
    use std::os::unix::fs::symlink;
    let base = &TempDir::new("refresh-relink").path;
    let root = base.join("root");
    fs::create_dir(&root).unwrap();
    fs::create_dir_all(base.join("one/inner")).unwrap();
    fs::create_dir(base.join("two")).unwrap();
    symlink(base.join("one/inner"), root.join("deep")).unwrap();
    symlink(base.join("one"), root.join("link")).unwrap();
    let (mut state, emitted, _) = start(&root, WatchOptions::default(), true, 100);
    let (watch, log) = fake_watcher(|_| None);
    state.install(Ok(watch)).unwrap();
    let now = Instant::now();
    change(&mut state, base, "one/inner/a.rs", false, now);
    change(&mut state, base, "one/b.rs", false, now);
    state.tick(now + MS(300));
    assert_eq!(emitted.lock().unwrap()[0].removed, ["deep/a.rs", "link/b.rs"]);
    change(&mut state, &root, "link", false, now + MS(400));
    fs::remove_file(root.join("link")).unwrap();
    symlink(base.join("two"), root.join("link")).unwrap();
    state.tick(now + MS(600));
    assert_eq!(state.next_deadline(), Some(now + MS(650)));
    state.tick(now + MS(650));
    assert_eq!(log.lock().unwrap().iter().filter(|l| l.starts_with("unwatch")).count(), 1);
    change(&mut state, base, "two/new.rs", false, now + MS(700));
    state.tick(now + MS(1000));
    assert_eq!(emitted.lock().unwrap()[1].removed, ["link/new.rs"]);
}
