use std::collections::HashMap;
use std::sync::Arc;

use watcher_scope::EventFilter;
use watcher_scope::PathVerdict;
use ::shared_model::ScanConfig;
use ::source_data::PROJECT_CONFIG_FILENAME;
use shared_model::Language;
use shared::test_support::TempDir;

#[test]
fn source_detection_honours_project_overrides_and_skips_ignored_and_index_paths() {
    let root = &TempDir::new("filter-classify").path;
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    let config = ScanConfig {
        index_folder: "cg-alt".into(),
        overrides: HashMap::from([(".tmpl".into(), Language::Typescript)]),
        ..Default::default()
    };
    let f = EventFilter::build(root, Arc::new(move || config.clone()));
    assert_eq!(f.classify("views/a.tmpl"), PathVerdict::Source);
    assert_eq!(f.classify("cg-alt/a.rs"), PathVerdict::Ignored);
    assert_eq!(f.classify("sub/.git/HEAD"), PathVerdict::Ignored);
    assert_eq!(f.classify("src/a.rs"), PathVerdict::Source);
    assert_eq!(f.classify("src/a.ts"), PathVerdict::Source);
    assert_eq!(f.classify("README.md"), PathVerdict::NonSource);
    assert_eq!(f.classify("gen/a.rs"), PathVerdict::Ignored);
    assert_eq!(f.classify("node_modules/x/index.js"), PathVerdict::Ignored);
    assert_eq!(f.classify(".git/HEAD"), PathVerdict::Ignored);
    // CodeGraph's folder is skipped whatever folder the default settings name.
    assert_eq!(f.classify(".codegraph/codegraph.db"), PathVerdict::Ignored);
    assert_eq!(f.classify("sub/.codegraph-win/x.rs"), PathVerdict::Ignored);
}

#[test]
fn scope_files_win_over_an_exclude_that_covers_them() {
    let config = ScanConfig { exclude: vec!["*.json".into(), ".*".into()], ..ScanConfig::default() };
    let root = &TempDir::new("filter-exclusions").path;
    let f = EventFilter::build(root, Arc::new(move || config.clone()));
    assert_eq!(f.classify(PROJECT_CONFIG_FILENAME), PathVerdict::ScopeFile);
    assert_eq!(f.classify(".gitignore"), PathVerdict::ScopeFile);
    assert_eq!(f.classify(".git/info/exclude"), PathVerdict::ScopeFile);
}

#[test]
fn a_nested_gitignore_counts_only_inside_the_scope() {
    let root = &TempDir::new("filter-nested").path;
    let f = EventFilter::build(root, Arc::new(ScanConfig::default));
    assert_eq!(f.classify("packages/app/.gitignore"), PathVerdict::ScopeFile);
    assert_eq!(f.classify("node_modules/left-pad/.gitignore"), PathVerdict::Ignored);
}

#[test]
fn rebuild_reads_the_latest_settings() {
    let root = &TempDir::new("scope-reload").path;
    let settings = Arc::new(std::sync::Mutex::new(ScanConfig::default()));
    let source = settings.clone();
    let mut filter = EventFilter::build(root, Arc::new(move || source.lock().unwrap().clone()));
    assert_eq!(filter.classify("main.rs"), PathVerdict::Source);
    settings.lock().unwrap().exclude.push("main.rs".into());
    assert_eq!(filter.classify("main.rs"), PathVerdict::Source);
    filter.rebuild();
    assert_eq!(filter.classify("main.rs"), PathVerdict::Ignored);
}
