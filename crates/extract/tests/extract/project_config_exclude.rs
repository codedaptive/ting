// codechi:test rit
//! `ccting.json` `exclude` (the fork's `exclude-config.test.ts`): paths kept out of the index even when git tracks
//! them. Two layers: the loader, and the scan on the git and filesystem-walk paths, where a tracked folder is the case
//! `.gitignore` cannot reach.

use std::fs;
use std::time::{Duration, SystemTime};

use serde_json::json;
use ::source_files::load_exclude_patterns;
use ::source_files::load_extension_overrides;
use ::source_files::load_include_ignored_patterns;
use ::source_files::load_scan_config;
use ::source_files::test_support::{config_path, set_mtime, strings, write_config};

use crate::discovery_support::{make_repo, scan, temp_tree, write};
use crate::project_config_support::{has, under, write_json};

#[test]
fn the_exclude_loader_is_empty_without_a_config() {
    let dir = temp_tree("exclude-loader-empty");
    assert!(load_exclude_patterns(&dir.root).is_empty());
}

#[test]
fn the_exclude_loader_loads_a_well_formed_array() {
    let dir = temp_tree("exclude-loader-array");
    write_json(&dir.root, &json!({"exclude": ["static/", "**/vendor/**"]}));
    assert_eq!(load_exclude_patterns(&dir.root), strings(&["static/", "**/vendor/**"]));
}

#[test]
fn the_exclude_loader_trims_and_drops_blank_and_non_string_entries() {
    let dir = temp_tree("exclude-loader-trim");
    write_json(&dir.root, &json!({"exclude": ["  static/  ", "", "   ", 42, null, "vendor/"]}));
    assert_eq!(load_exclude_patterns(&dir.root), strings(&["static/", "vendor/"]));
}

#[test]
fn the_exclude_loader_ignores_a_non_array_value() {
    let dir = temp_tree("exclude-loader-nonarray");
    write_json(&dir.root, &json!({"exclude": "static/"}));
    assert!(load_exclude_patterns(&dir.root).is_empty());
}

#[test]
fn the_exclude_loader_ignores_malformed_json() {
    let dir = temp_tree("exclude-loader-malformed");
    write_config(&dir.root, "{ not: valid json ");
    assert!(load_exclude_patterns(&dir.root).is_empty());
}

#[test]
fn the_exclude_loader_shares_one_parse_with_the_other_keys() {
    let dir = temp_tree("exclude-loader-shared");
    write_json(
        &dir.root,
        &json!({"extensions": {".foo": "typescript"}, "includeIgnored": ["pkgs/"], "exclude": ["static/"]}),
    );
    assert_eq!(load_extension_overrides(&dir.root).len(), 1);
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["pkgs/"]));
    assert_eq!(load_exclude_patterns(&dir.root), strings(&["static/"]));
}

#[test]
fn the_exclude_loader_picks_up_a_changed_config() {
    let dir = temp_tree("exclude-loader-changed");
    write_json(&dir.root, &json!({"exclude": ["static/"]}));
    assert_eq!(load_exclude_patterns(&dir.root), strings(&["static/"]));

    write_json(&dir.root, &json!({"exclude": ["assets/"]}));
    set_mtime(&config_path(&dir.root), SystemTime::now() + Duration::from_secs(2));
    assert_eq!(load_exclude_patterns(&dir.root), strings(&["assets/"]));
}

#[test]
fn the_exclude_loader_drops_the_patterns_when_the_config_is_removed() {
    let dir = temp_tree("exclude-loader-removed");
    write_json(&dir.root, &json!({"exclude": ["static/"]}));
    assert_eq!(load_exclude_patterns(&dir.root), strings(&["static/"]));
    fs::remove_file(config_path(&dir.root)).unwrap();
    assert!(load_exclude_patterns(&dir.root).is_empty());
}

#[test]
fn exclude_keeps_a_tracked_folder_out_on_the_git_path() {
    let dir = temp_tree("exclude-scan-git");
    let root = dir.root.as_path();
    write(root, "app/main.ts", "export const x = 1;\n");
    write(root, "static/theme/widget1.js", "export const w = 1;\n");
    write(root, "static/theme/widget2.js", "export const w = 2;\n");
    make_repo(root);

    let before = scan(root, &load_scan_config(root));
    assert!(has(&before, "app/main.ts"));
    assert!(under(&before, "static/"));

    write_json(root, &json!({"exclude": ["static/"]}));
    let after = scan(root, &load_scan_config(root));
    assert!(has(&after, "app/main.ts"));
    assert!(!under(&after, "static/"));
}

#[test]
fn exclude_drops_a_folder_on_the_filesystem_walk_path_too() {
    let dir = temp_tree("exclude-scan-walk");
    let root = dir.root.as_path();
    write(root, "app/main.ts", "export const x = 1;\n");
    write(root, "static/theme/widget1.js", "export const w = 1;\n");
    write_json(root, &json!({"exclude": ["static/"]}));
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "app/main.ts"));
    assert!(!under(&files, "static/"));
}

#[test]
fn exclude_supports_a_double_star_glob() {
    let dir = temp_tree("exclude-scan-glob");
    let root = dir.root.as_path();
    write(root, "src/a.ts", "export const x = 1;\n");
    write(root, "packages/x/vendor/lib1.js", "export const v = 1;\n");
    write(root, "packages/y/vendor/lib2.js", "export const v = 2;\n");
    make_repo(root);
    write_json(root, &json!({"exclude": ["**/vendor/**"]}));
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "src/a.ts"));
    assert!(!files.iter().any(|file| file.contains("/vendor/")));
}

#[test]
fn without_an_exclude_config_everything_is_indexed() {
    let dir = temp_tree("exclude-scan-none");
    let root = dir.root.as_path();
    write(root, "app/main.ts", "export const x = 1;\n");
    write(root, "static/theme/widget1.js", "export const w = 1;\n");
    make_repo(root);
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "app/main.ts"));
    assert!(under(&files, "static/"));
}
