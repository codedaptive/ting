// codechi:test rit
use std::collections::HashMap;
use std::fs::{self, FileTimes};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::shared_status::SharedStatus;
use super::watch_state::WatchState;
use super::watcher_test_support::state_for;
use ::source_files::{ScanConfig, PROJECT_CONFIG_FILENAME};
use ::repo_state::git::temp_dir;
use crate::FileWatcher;
use crate::WatchOptions;
use crate::WatchProbe;

/// The default watch options with the watch policy fixed on, whatever the machine's environment says.
fn default_watch() -> WatchOptions {
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    WatchOptions { probe, ..WatchOptions::default() }
}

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
fn rit_a_started_watcher_hands_out_the_scope_it_filters_by() {
    let root = temp_dir("watcher-scope");
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let watcher = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {}).unwrap();
    let scope = watcher.scope().expect("published at start");
    assert!(scope.ignores("gen/a.rs"));
    assert!(!scope.ignores("src/a.rs"));
}

#[test]
fn rit_scan_config_default_watch_scope_follows_the_root_config() {
    let root = temp_dir("scan-config-watch-scope");
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/"]}"#).unwrap();
    let watcher = FileWatcher::start(&root, default_watch(), |_| {}).unwrap();
    let scope = watcher.scope().expect("published at start");
    assert!(scope.ignores("gen/a.rs"), "the root's exclude is in the default watch scope");
    assert!(!scope.ignores("src/a.rs"));
}

#[test]
fn rit_scan_config_default_watch_reloads_the_root_config_when_it_changes() {
    let root = temp_dir("scan-config-watch-reload");
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["old/"]}"#).unwrap();
    let (mut state, _) = state_for(&root, Duration::from_millis(500));
    assert!(state.filter.scope.ignores("old/a.rs"), "initial scope loads the root's config");
    rewrite_config(&root, r#"{"exclude":["gen/"]}"#);
    state.handle_change(PROJECT_CONFIG_FILENAME, false, Instant::now());
    assert!(state.filter.scope.ignores("gen/a.rs"), "the edited exclude is in the rebuilt scope");
    assert!(!state.filter.scope.ignores("old/a.rs"), "the replaced exclude is gone");
}

#[test]
fn rit_scan_config_injected_source_is_authoritative_over_the_root_config() {
    let root = temp_dir("scan-config-injected");
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["old/"]}"#).unwrap();
    let options = WatchOptions {
        scan_config: Some(Arc::new(|| ScanConfig {
            exclude: vec!["gen/".into()],
            ..ScanConfig::default()
        })),
        ..default_watch()
    };
    let watcher = FileWatcher::start(&root, options, |_| {}).unwrap();
    let scope = watcher.scope().expect("published at start");
    assert!(scope.ignores("gen/a.rs"));
    assert!(!scope.ignores("old/a.rs"), "the root's exclude is not merged into the injected settings");
}

#[test]
fn rit_scan_config_injected_empty_source_is_authoritative_over_the_root_config() {
    let root = temp_dir("scan-config-injected-empty");
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/"]}"#).unwrap();
    let options = WatchOptions {
        scan_config: Some(Arc::new(ScanConfig::default)),
        ..default_watch()
    };
    let watcher = FileWatcher::start(&root, options, |_| {}).unwrap();
    assert!(!watcher.scope().expect("published at start").ignores("gen/a.rs"));
}

#[test]
fn rit_scan_config_injected_source_is_read_again_at_each_rebuild() {
    let root = temp_dir("scan-config-injected-live");
    let excludes = Arc::new(Mutex::new(Vec::<String>::new()));
    let current = excludes.clone();
    let options = WatchOptions {
        scan_config: Some(Arc::new(move || ScanConfig {
            exclude: current.lock().unwrap().clone(),
            ..ScanConfig::default()
        })),
        ..default_watch()
    };
    let mut state = WatchState::new(&root, &options, Box::new(|_| {}), Arc::new(SharedStatus::default()));
    assert!(!state.filter.scope.ignores("gen/a.rs"));
    excludes.lock().unwrap().push("gen/".into());
    state.handle_change(PROJECT_CONFIG_FILENAME, false, Instant::now());
    assert!(state.filter.scope.ignores("gen/a.rs"), "the injected source answers again on each rebuild");
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/"]}"#).unwrap();
    excludes.lock().unwrap().clear();
    state.handle_change(PROJECT_CONFIG_FILENAME, false, Instant::now());
    assert!(!state.filter.scope.ignores("gen/a.rs"), "an empty callback result stays authoritative on reload");
}
