// codechi:test rit
use std::sync::Arc;

use super::event_filter::EventFilter;
use ::source_files::ScanConfig;
use ::repo_state::git::temp_dir;

#[test]
fn folder_rules_match_the_folder_form_and_the_root_is_never_ignored() {
    let root = temp_dir("filter-dirs");
    std::fs::write(root.join(".gitignore"), "out-dir/\n").unwrap();
    let f = EventFilter::build(&root, Arc::new(ScanConfig::default));
    assert!(!f.ignores_dir(""));
    assert!(!f.ignores_dir("src"));
    assert!(f.ignores_dir("out-dir"));
    assert!(f.ignores_dir("node_modules"));
    assert!(f.ignores_dir("pkg/node_modules"));
    assert!(f.ignores_dir(".git"));
    assert!(f.ignores_dir(".codegraph"));
}
