// codechi:test rit
//! `ccting.json` `include` (the fork's `include-config.test.ts`): first-party source forced into the index even when
//! `.gitignore` drops it. Three layers: the loader, the scan on the git and filesystem-walk paths, and the scope the
//! watcher judges paths by. Discovery is called with the config `load_scan_config` returns.

use std::fs;
use std::time::{Duration, SystemTime};

use serde_json::json;
use ::source_files::build_scope_ignore;
use ::source_files::load_exclude_patterns;
use ::source_files::load_extension_overrides;
use ::source_files::load_include_ignored_patterns;
use ::source_files::load_include_patterns;
use ::source_files::load_scan_config;
use ::source_files::test_support::{config_path, set_mtime, strings, write_config};

use crate::discovery_support::{git, make_repo, scan, temp_tree, write};
use crate::project_config_support::{has, under, write_json};

#[test]
fn the_include_loader_is_empty_without_a_config() {
    let dir = temp_tree("include-loader-empty");
    assert!(load_include_patterns(&dir.root).is_empty());
}

#[test]
fn the_include_loader_loads_a_well_formed_array() {
    let dir = temp_tree("include-loader-array");
    write_json(&dir.root, &json!({"include": ["Tools/", "Local/**"]}));
    assert_eq!(load_include_patterns(&dir.root), strings(&["Tools/", "Local/**"]));
}

#[test]
fn the_include_loader_trims_and_drops_blank_and_non_string_entries() {
    let dir = temp_tree("include-loader-trim");
    write_json(&dir.root, &json!({"include": ["  Tools/  ", "", "   ", 42, null, "Local/"]}));
    assert_eq!(load_include_patterns(&dir.root), strings(&["Tools/", "Local/"]));
}

#[test]
fn the_include_loader_ignores_a_non_array_value() {
    let dir = temp_tree("include-loader-nonarray");
    write_json(&dir.root, &json!({"include": "Tools/"}));
    assert!(load_include_patterns(&dir.root).is_empty());
}

#[test]
fn the_include_loader_ignores_malformed_json() {
    let dir = temp_tree("include-loader-malformed");
    write_config(&dir.root, "{ not: valid json ");
    assert!(load_include_patterns(&dir.root).is_empty());
}

#[test]
fn the_include_loader_shares_one_parse_with_the_other_keys() {
    let dir = temp_tree("include-loader-shared");
    write_json(
        &dir.root,
        &json!({
            "extensions": {".foo": "typescript"},
            "includeIgnored": ["pkgs/"],
            "exclude": ["static/"],
            "include": ["Tools/"],
        }),
    );
    assert_eq!(load_extension_overrides(&dir.root).len(), 1);
    assert_eq!(load_include_ignored_patterns(&dir.root), strings(&["pkgs/"]));
    assert_eq!(load_exclude_patterns(&dir.root), strings(&["static/"]));
    assert_eq!(load_include_patterns(&dir.root), strings(&["Tools/"]));
}

#[test]
fn the_include_loader_picks_up_a_changed_config() {
    let dir = temp_tree("include-loader-changed");
    write_json(&dir.root, &json!({"include": ["Tools/"]}));
    assert_eq!(load_include_patterns(&dir.root), strings(&["Tools/"]));

    write_json(&dir.root, &json!({"include": ["Local/"]}));
    set_mtime(&config_path(&dir.root), SystemTime::now() + Duration::from_secs(2));
    assert_eq!(load_include_patterns(&dir.root), strings(&["Local/"]));
}

#[test]
fn the_include_loader_drops_the_patterns_when_the_config_is_removed() {
    let dir = temp_tree("include-loader-removed");
    write_json(&dir.root, &json!({"include": ["Tools/"]}));
    assert_eq!(load_include_patterns(&dir.root), strings(&["Tools/"]));
    fs::remove_file(config_path(&dir.root)).unwrap();
    assert!(load_include_patterns(&dir.root).is_empty());
}

#[test]
fn include_indexes_gitignored_source_on_the_git_path() {
    let dir = temp_tree("include-scan-git");
    let root = dir.root.as_path();
    write(root, "app/main.ts", "export const x = 1;\n");
    write(root, "Tools/gen.py", "def gen():\n    return 1\n");
    write(root, ".gitignore", "Tools/\n");
    make_repo(root);

    let before = scan(root, &load_scan_config(root));
    assert!(has(&before, "app/main.ts"));
    assert!(!under(&before, "Tools/"));

    write_json(root, &json!({"include": ["Tools/"]}));
    let after = scan(root, &load_scan_config(root));
    assert!(has(&after, "app/main.ts"));
    assert!(has(&after, "Tools/gen.py"));
}

#[test]
fn include_forces_gitignored_source_in_on_the_filesystem_walk_path() {
    let dir = temp_tree("include-scan-walk");
    let root = dir.root.as_path();
    write(root, "app/main.ts", "export const x = 1;\n");
    write(root, "Tools/gen.py", "def gen():\n    return 1\n");
    write(root, ".gitignore", "Tools/\n");
    write_json(root, &json!({"include": ["Tools/"]}));
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "app/main.ts"));
    assert!(has(&files, "Tools/gen.py"));
}

#[test]
fn include_supports_a_recursive_glob_and_nested_folders() {
    let dir = temp_tree("include-scan-glob");
    let root = dir.root.as_path();
    write(root, "src/a.ts", "export const x = 1;\n");
    write(root, "Local/ts/a.ts", "export const x = 1;\n");
    write(root, "Local/ts/nested/b.ts", "export const x = 1;\n");
    write(root, ".gitignore", "Local/\n");
    make_repo(root);
    write_json(root, &json!({"include": ["Local/**"]}));
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "Local/ts/a.ts"));
    assert!(has(&files, "Local/ts/nested/b.ts"));
}

#[test]
fn an_explicit_exclude_wins_over_include() {
    let dir = temp_tree("include-scan-exclude-wins");
    let root = dir.root.as_path();
    write(root, "Tools/keep.py", "def k():\n    return 1\n");
    write(root, "Tools/secret/drop.py", "def d():\n    return 1\n");
    write(root, ".gitignore", "Tools/\n");
    make_repo(root);
    write_json(root, &json!({"include": ["Tools/"], "exclude": ["Tools/secret/"]}));
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "Tools/keep.py"));
    assert!(!under(&files, "Tools/secret/"));
}

#[test]
fn an_excluded_subtree_under_an_included_folder_stays_out() {
    let dir = temp_tree("include-scan-prune");
    let root = dir.root.as_path();
    write(root, "Local/frontend/src/app.ts", "export const x = 1;\n");
    write(root, "Local/frontend/src/util.ts", "export const x = 1;\n");
    write(root, "Local/frontend/third_party/lib/a.ts", "export const x = 1;\n");
    write(root, "Local/frontend/third_party/lib/nested/b.ts", "export const x = 1;\n");
    write(root, ".gitignore", "Local/\n");
    make_repo(root);
    write_json(root, &json!({"include": ["Local/frontend/"], "exclude": ["Local/frontend/third_party/"]}));
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "Local/frontend/src/app.ts"));
    assert!(has(&files, "Local/frontend/src/util.ts"));
    assert!(!under(&files, "Local/frontend/third_party/"));
}

#[test]
fn include_never_resurrects_a_default_ignored_folder() {
    let dir = temp_tree("include-scan-defaults");
    let root = dir.root.as_path();
    write(root, "src/a.ts", "export const x = 1;\n");
    write(root, "node_modules/pkg/index.js", "module.exports = 1;\n");
    make_repo(root);
    write_json(root, &json!({"include": ["node_modules/"]}));
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "src/a.ts"));
    assert!(!under(&files, "node_modules/"));
}

#[test]
fn without_an_include_config_gitignored_source_stays_out() {
    let dir = temp_tree("include-scan-none");
    let root = dir.root.as_path();
    write(root, "app/main.ts", "export const x = 1;\n");
    write(root, "Tools/gen.py", "def gen():\n    return 1\n");
    write(root, ".gitignore", "Tools/\n");
    make_repo(root);
    let files = scan(root, &load_scan_config(root));
    assert!(has(&files, "app/main.ts"));
    assert!(!under(&files, "Tools/"));
}

#[test]
fn the_scope_keeps_an_included_file_and_its_gitignored_folder_watchable() {
    let dir = temp_tree("include-scope");
    let root = dir.root.as_path();
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "Tools/\nOther/\n");
    write_json(root, &json!({"include": ["Tools/"]}));
    let scope = build_scope_ignore(root, &load_scan_config(root), None);
    assert!(!scope.ignores("Tools/gen.py"));
    assert!(!scope.ignores("Tools/"));
    assert!(scope.ignores("Other/"));
    assert!(scope.ignores("Other/x.py"));
}

#[test]
fn the_scope_still_ignores_everything_without_an_include() {
    let dir = temp_tree("include-scope-none");
    let root = dir.root.as_path();
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "Tools/\nOther/\n");
    write_json(root, &json!({}));
    let scope = build_scope_ignore(root, &load_scan_config(root), None);
    assert!(scope.ignores("Tools/gen.py"));
    assert!(scope.ignores("Tools/"));
}
