use std::collections::HashMap;
use std::fs;
use std::sync::Arc;
use shared_model::ScanConfig;
use source_data::PROJECT_CONFIG_FILENAME;
use shared::test_support::TempDir;
use watcher_policy::{WatchOptions, WatchProbe};
use watcher_runtime::FileWatcher;

/// The default watch options with the watch policy fixed on, whatever the machine's environment says.
fn default_watch() -> WatchOptions {
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    WatchOptions { probe, ..WatchOptions::default() }
}

#[test]
fn the_published_scope_honours_gitignore_and_uses_the_injected_config_in_place_of_the_root() {
    let root = &TempDir::new("watcher-scope").path;
    fs::write(root.join(".gitignore"), "ignored/\n").unwrap();
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["old/"]}"#).unwrap();
    let options = WatchOptions {
        scan_config: Some(Arc::new(|| ScanConfig {
            exclude: vec!["gen/".into()],
            ..ScanConfig::default()
        })),
        ..default_watch()
    };
    let watcher = FileWatcher::start(root, options, |_| {}).unwrap();
    let scope = watcher.scope().expect("published at start");
    assert!(scope.ignores("gen/a.rs"));
    assert!(scope.ignores("ignored/a.rs"));
    assert!(!scope.ignores("src/a.rs"));
    assert!(!scope.ignores("old/a.rs"), "the root's exclude is not merged into the injected settings");
}
