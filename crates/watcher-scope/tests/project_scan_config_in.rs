use std::fs;

use watcher_scope::project_index::project_scan_config_in;
use ::source_files::PROJECT_CONFIG_FILENAME;
use shared::test_support::TempDir;

#[test]
fn names_the_folder_and_keeps_the_roots_settings() {
    let root = &TempDir::new("scan-policy-in").path;
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/"]}"#).unwrap();
    let config = project_scan_config_in(root, "cg-alt");
    assert_eq!(config.index_folder, "cg-alt");
    assert_eq!(config.exclude, ["gen/"]);
}
