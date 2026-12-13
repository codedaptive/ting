use super::*;
use std::fs::{self, FileTimes};
use source_model::ScanConfig;
use source_data::PROJECT_CONFIG_FILENAME;

/// Replaces the root's `ccting.json` and moves its modification time an hour on, so the mtime-cached loader
/// reads the new file without waiting.
fn rewrite_config(root: &Path, body: &str) {
    let path = root.join(PROJECT_CONFIG_FILENAME);
    let previous = fs::metadata(&path).unwrap().modified().unwrap();
    fs::write(&path, body).unwrap();
    let later = previous + Duration::from_secs(3600);
    fs::File::options().write(true).open(&path).unwrap().set_times(FileTimes::new().set_modified(later)).unwrap();
}

#[test]
fn scan_config_default_watch_reloads_the_root_config_when_it_changes() {
    let root = &TempDir::new("scan-config-watch-reload").path;
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["old/"]}"#).unwrap();
    let (mut state, _, status) = start(root, WatchOptions::default(), false, 100);
    assert!(status.scope.lock().unwrap().as_ref().unwrap().ignores("old/a.rs"), "initial scope loads the root's config");
    rewrite_config(root, r#"{"exclude":["gen/"]}"#);
    change(&mut state, root, PROJECT_CONFIG_FILENAME, false, Instant::now());
    assert!(status.scope.lock().unwrap().as_ref().unwrap().ignores("gen/a.rs"), "the edited exclude is in the rebuilt scope");
    assert!(!status.scope.lock().unwrap().as_ref().unwrap().ignores("old/a.rs"), "the replaced exclude is gone");
}

#[test]
fn scan_config_injected_source_is_read_again_at_each_rebuild() {
    let root = &TempDir::new("scan-config-injected-live").path;
    let excludes = Arc::new(Mutex::new(Vec::<String>::new()));
    let current = excludes.clone();
    let options = WatchOptions {
        scan_config: Some(Arc::new(move || ScanConfig {
            exclude: current.lock().unwrap().clone(),
            ..ScanConfig::default()
        })),
        ..Default::default()
    };
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/"]}"#).unwrap();
    let (mut state, _, status) = start(root, options, false, 100);
    assert!(!status.scope.lock().unwrap().as_ref().unwrap().ignores("gen/a.rs"));
    excludes.lock().unwrap().push("gen/".into());
    change(&mut state, root, PROJECT_CONFIG_FILENAME, false, Instant::now());
    assert!(status.scope.lock().unwrap().as_ref().unwrap().ignores("gen/a.rs"), "the injected source answers again on each rebuild");
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/"]}"#).unwrap();
    excludes.lock().unwrap().clear();
    change(&mut state, root, PROJECT_CONFIG_FILENAME, false, Instant::now());
    assert!(!status.scope.lock().unwrap().as_ref().unwrap().ignores("gen/a.rs"), "an empty callback result stays authoritative on reload");
}

#[test]
fn ignore_edits_publish_the_new_scope_before_rescanning() {
    let root = &TempDir::new("ignore-reload").path;
    let (mut state, emitted, status) = start(root, WatchOptions::default(), false, 100);
    let now = Instant::now();
    change(&mut state, root, "gen/a.rs", false, now);
    fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    change(&mut state, root, ".gitignore", false, now);
    assert!(status.scope.lock().unwrap().as_ref().unwrap().ignores("gen/b.rs"));
    change(&mut state, root, "gen/b.rs", false, now);
    state.tick(now + MS(50));
    state.tick(now + MS(350));
    assert_eq!(*emitted.lock().unwrap(), [ChangeSet { removed: vec!["gen/a.rs".into()], full_rescan:true, ..Default::default() }]);
    change(&mut state, root, ".git/info/exclude", false, now + MS(500));
    state.tick(now + MS(550));
    state.tick(now + MS(850));
    assert!(emitted.lock().unwrap()[1].full_rescan);
}
