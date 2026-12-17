// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use super::event_filter::EventFilter;
use ::source_files::ScanConfig;
use ::repo_state::git::temp_dir;

#[test]
fn rit_loads_the_settings_once_and_applies_the_root_gitignore() {
    let root = temp_dir("filter-build");
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    let loads = Arc::new(AtomicUsize::new(0));
    let counter = loads.clone();
    let filter = EventFilter::build(&root, Arc::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
        ScanConfig { exclude: vec!["secret/".into()], ..ScanConfig::default() }
    }));
    assert_eq!(loads.load(Ordering::SeqCst), 1);
    assert_eq!(filter.config.exclude, vec!["secret/".to_string()]);
    assert!(filter.scope.ignores("gen/"));
    assert!(filter.scope.ignores("secret/a.rs"));
    assert!(!filter.scope.ignores("src/a.rs"));
}
