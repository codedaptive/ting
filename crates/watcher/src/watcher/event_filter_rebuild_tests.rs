// codechi:test rit
use std::sync::{Arc, Mutex};

use super::event_filter::EventFilter;
use ::source_files::ScanConfig;
use ::repo_state::git::temp_dir;

#[test]
fn rit_picks_up_an_edited_gitignore_and_new_settings() {
    let root = temp_dir("filter-rebuild");
    let exclude = Arc::new(Mutex::new(Vec::<String>::new()));
    let current = exclude.clone();
    let mut filter = EventFilter::build(&root, Arc::new(move || ScanConfig { exclude: current.lock().unwrap().clone(), ..ScanConfig::default() }));
    assert!(!filter.scope.ignores("gen/"));
    assert!(!filter.scope.ignores("old/a.rs"));
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    exclude.lock().unwrap().push("old/".into());
    filter.rebuild();
    assert!(filter.scope.ignores("gen/"));
    assert!(filter.scope.ignores("old/a.rs"));
}
