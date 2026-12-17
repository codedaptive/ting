use std::collections::HashMap;
use std::fs::{self, FileTimes};
use std::time::Duration;

use watcher_scope::project_index::project_scan_config;
use ::shared_model::ScanConfig;
use ::source_data::PROJECT_CONFIG_FILENAME;
use shared_model::Language;
use shared::test_support::TempDir;

#[test]
#[allow(clippy::needless_update)] // keeps this test compiling when extract adds a ScanConfig field
fn an_explicit_snapshot_replaces_every_project_setting_even_when_empty() {
    let root = &TempDir::new("scan-policy-explicit").path;
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["root/"]}"#).unwrap();
    let explicit = ScanConfig {
        include: vec!["included/".into()],
        exclude: vec!["excluded/".into()],
        include_ignored: vec!["vendor/".into()],
        overrides: HashMap::from([(".tmpl".into(), Language::Typescript)]),
        ..ScanConfig::default()
    };
    let mut snapshot = project_scan_config(root, Some(&explicit));
    assert_eq!(snapshot, explicit);
    snapshot.exclude.clear();
    assert_eq!(
        explicit.exclude,
        ["excluded/"],
        "the returned snapshot is owned"
    );
    assert_eq!(
        project_scan_config(root, Some(&ScanConfig::default())),
        ScanConfig::default()
    );
}

#[test]
fn absent_settings_load_the_given_root_again_for_each_operation() {
    let parent = &TempDir::new("scan-policy-root").path;
    let root = parent.join("project");
    fs::create_dir(&root).unwrap();
    fs::write(parent.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["parent/"]}"#).unwrap();
    let path = root.join(PROJECT_CONFIG_FILENAME);
    fs::write(&path, r#"{"exclude":["old/"]}"#).unwrap();
    let snapshot = project_scan_config(&root, None);
    assert_eq!(snapshot.exclude, ["old/"]);
    let previous = fs::metadata(&path).unwrap().modified().unwrap();
    fs::write(&path, r#"{"exclude":["new/"]}"#).unwrap();
    // Advance by an hour to invalidate the mtime cache without sleeps or same-tick rewrite assumptions.
    fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(FileTimes::new().set_modified(previous + Duration::from_secs(3600)))
        .unwrap();
    assert_eq!(project_scan_config(&root, None).exclude, ["new/"]);
    assert_eq!(
        snapshot.exclude,
        ["old/"],
        "an operation keeps its coherent snapshot"
    );
}
