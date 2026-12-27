// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;

use super::event_filter::EventFilter;
use super::path_verdict::PathVerdict;
use ::source_files::{ScanConfig, PROJECT_CONFIG_FILENAME};
use ::shared::Language;
use ::repo_state::git::temp_dir;

fn filter(gitignore: &str, config: ScanConfig) -> EventFilter {
    let root = temp_dir("filter-classify");
    std::fs::write(root.join(".gitignore"), gitignore).unwrap();
    EventFilter::build(&root, Arc::new(move || config.clone()))
}

#[test]
fn source_files_in_scope_and_everything_else_by_its_rule() {
    let f = filter("gen/\n", ScanConfig::default());
    assert_eq!(f.classify("src/a.rs"), PathVerdict::Source);
    assert_eq!(f.classify("src/a.ts"), PathVerdict::Source);
    assert_eq!(f.classify("README.md"), PathVerdict::NonSource);
    assert_eq!(f.classify("gen/a.rs"), PathVerdict::Ignored);
    assert_eq!(f.classify("node_modules/x/index.js"), PathVerdict::Ignored);
    assert_eq!(f.classify(".git/HEAD"), PathVerdict::Ignored);
    let root = temp_dir("filter-classify-script");
    let scripts = EventFilter::build(&root, Arc::new(ScanConfig::default));
    for (rel, contents, expected) in [
        ("tool", "print(1)\n", PathVerdict::NonSource),
        ("run", "#!/usr/bin/env python3\n", PathVerdict::Source),
        ("notes.txt", "", PathVerdict::NonSource),
    ] {
        std::fs::write(root.join(rel), contents).unwrap();
        assert_eq!(scripts.classify(rel), expected, "{rel}");
    }
    assert_eq!(f.classify(".codegraph/codegraph.db"), PathVerdict::Ignored);
    assert_eq!(f.classify("sub/.codegraph-win/x.rs"), PathVerdict::Ignored);
}

#[test]
fn the_settings_index_folder_is_ignored() {
    let f = filter("", ScanConfig { index_folder: "cg-alt".into(), ..ScanConfig::default() });
    assert_eq!(f.classify("cg-alt/a.rs"), PathVerdict::Ignored);
    assert_eq!(f.classify("src/a.rs"), PathVerdict::Source);
}

#[test]
fn scope_files_win_over_an_exclude_that_covers_them() {
    let config = ScanConfig { exclude: vec!["*.json".into(), ".*".into()], ..ScanConfig::default() };
    let f = filter("", config);
    assert_eq!(f.classify(PROJECT_CONFIG_FILENAME), PathVerdict::ScopeFile);
    assert_eq!(f.classify(".gitignore"), PathVerdict::ScopeFile);
    assert_eq!(f.classify(".git/info/exclude"), PathVerdict::ScopeFile);
}

#[test]
fn a_nested_gitignore_counts_only_inside_the_scope() {
    let f = filter("", ScanConfig::default());
    assert_eq!(f.classify("packages/app/.gitignore"), PathVerdict::ScopeFile);
    assert_eq!(f.classify("node_modules/left-pad/.gitignore"), PathVerdict::Ignored);
}

#[test]
fn extension_overrides_make_a_source_file() {
    let config = ScanConfig { overrides: HashMap::from([(".tmpl".to_string(), Language::Typescript)]), ..ScanConfig::default() };
    assert_eq!(filter("", config).classify("views/a.tmpl"), PathVerdict::Source);
}
