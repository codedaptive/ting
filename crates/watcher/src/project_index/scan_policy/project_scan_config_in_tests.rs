// codechi:test rit
use std::fs;

use super::project_scan_config_in;
use ::source_files::PROJECT_CONFIG_FILENAME;
use ::repo_state::git::temp_dir;

#[test]
fn names_the_folder_and_keeps_the_roots_settings() {
    let root = temp_dir("scan-policy-in");
    fs::write(root.join(PROJECT_CONFIG_FILENAME), r#"{"exclude":["gen/"]}"#).unwrap();
    let config = project_scan_config_in(&root, "cg-alt");
    assert_eq!(config.index_folder, "cg-alt");
    assert_eq!(config.exclude, ["gen/"]);
}
