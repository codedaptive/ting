// codechi:test zit
use std::collections::BTreeMap;

use super::{
    changed_module_configs, module_config_digest, module_config_snapshot,
    parse_module_config_snapshot, resolved_module_config_snapshot,
};
use crate::context::MemoryContext;

use super::module_config_snapshot_tests::{cargo_fixture, cargo_fixture_stamp, CARGO_CORE, CARGO_ROOT};

#[test]
fn zut_resolved_cargo_snapshot_matches_fork_stamp() {
    let ctx = cargo_fixture(CARGO_ROOT, CARGO_CORE);
    assert_eq!(resolved_module_config_snapshot(&ctx, None), serde_json::to_string(&cargo_fixture_stamp()).unwrap());
}

const WEB: &str = r#"{"extends":"./tsconfig.app.json","compilerOptions":{"paths":{"@/*":["src/*"]}}}"#;
const WEB_PATHS_EDIT: &str = r#"{"extends":"./tsconfig.app.json","compilerOptions":{"paths":{"@/*":["lib/*"]}}}"#;
const WEB_STRICT_EDIT: &str = r#"{"extends":"./tsconfig.app.json","compilerOptions":{"paths":{"@/*":["src/*"]},"strict":true}}"#;
const APP: &str = r#"{"compilerOptions":{"target":"ES2020"}}"#;
const PARENT: &str = r#"{"compilerOptions":{"paths":{"~/*":["shared/*"]}}}"#;

fn web_context(config: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("apps/web/src/main.ts", "export {};");
    ctx.add_disk_file("apps/web/tsconfig.json", config);
    ctx.add_disk_file("apps/web/tsconfig.app.json", APP);
    ctx
}

#[test]
fn zut_resolved_module_config_snapshot_records_nested_config_and_extends() {
    let ctx = web_context(WEB);
    let expected = BTreeMap::from([
        ("apps/web/tsconfig.app.json".to_string(), module_config_digest(APP)),
        ("apps/web/tsconfig.json".to_string(), module_config_digest(WEB)),
        ("Cargo.toml".to_string(), "absent".to_string()),
        ("build/compile_commands.json".to_string(), "absent".to_string()),
        ("cmake-build-debug/compile_commands.json".to_string(), "absent".to_string()),
        ("cmake-build-release/compile_commands.json".to_string(), "absent".to_string()),
        ("compile_commands.json".to_string(), "absent".to_string()),
        ("out/compile_commands.json".to_string(), "absent".to_string()),
        ("go.mod".to_string(), "absent".to_string()),
        ("jsconfig.json".to_string(), "absent".to_string()),
        ("tsconfig.base.json".to_string(), "absent".to_string()),
        ("tsconfig.json".to_string(), "absent".to_string()),
    ]);
    assert_eq!(
        resolved_module_config_snapshot(&ctx, None),
        serde_json::to_string(&expected).unwrap()
    );
}

#[test]
fn zut_resolved_module_config_snapshot_identifies_nested_paths_edit() {
    let before = resolved_module_config_snapshot(&web_context(WEB), None);
    let after = resolved_module_config_snapshot(&web_context(WEB_PATHS_EDIT), Some(&before));
    assert_eq!(
        changed_module_configs(Some(&before), &after),
        ["apps/web/tsconfig.json"]
    );
}

#[test]
fn zut_resolved_module_config_snapshot_ignores_nested_strict_edit() {
    let before = resolved_module_config_snapshot(&web_context(WEB), None);
    let after = resolved_module_config_snapshot(&web_context(WEB_STRICT_EDIT), Some(&before));
    assert_eq!(
        parse_module_config_snapshot(Some(&before)).get("apps/web/tsconfig.json"),
        Some(&module_config_digest(WEB))
    );
    assert!(changed_module_configs(Some(&before), &after).is_empty());
}

#[test]
fn zut_resolved_module_config_snapshot_excludes_unread_configs_and_package() {
    let mut ctx = web_context(WEB);
    ctx.add_disk_file("apps/web/package.json", r#"{"name":"web"}"#);
    ctx.add_disk_file("tools/x/tsconfig.json", PARENT);
    ctx.add_disk_file("apps/tsconfig.json", PARENT);
    let snapshot = resolved_module_config_snapshot(&ctx, None);
    let entries = parse_module_config_snapshot(Some(&snapshot));
    assert_eq!(entries.get("apps/web/tsconfig.json"), Some(&module_config_digest(WEB)));
    assert!(!entries.contains_key("apps/web/package.json"));
    assert!(!entries.contains_key("tools/x/tsconfig.json"));
    assert!(!entries.contains_key("apps/tsconfig.json"));
}

#[test]
fn zut_resolved_module_config_snapshot_walks_past_config_without_aliases() {
    const NO_ALIASES: &str = r#"{"compilerOptions":{"strict":true}}"#;
    let mut ctx = MemoryContext::default();
    ctx.add_file("apps/web/src/main.ts", "export {};");
    ctx.add_disk_file("apps/web/tsconfig.json", NO_ALIASES);
    ctx.add_disk_file("apps/tsconfig.json", PARENT);
    let snapshot = resolved_module_config_snapshot(&ctx, None);
    let entries = parse_module_config_snapshot(Some(&snapshot));
    assert_eq!(entries.get("apps/web/tsconfig.json"), Some(&module_config_digest(NO_ALIASES)));
    assert_eq!(entries.get("apps/tsconfig.json"), Some(&module_config_digest(PARENT)));
}

#[test]
fn zut_resolved_module_config_snapshot_does_not_change_pre_resolution_snapshot() {
    let ctx = web_context(WEB);
    let before = module_config_snapshot(&ctx, None);
    let resolved = resolved_module_config_snapshot(&ctx, None);
    let before_entries = parse_module_config_snapshot(Some(&before));
    let resolved_entries = parse_module_config_snapshot(Some(&resolved));
    assert!(!before_entries.keys().any(|key| key.starts_with("apps/")));
    assert_eq!(resolved_entries.get("apps/web/tsconfig.json"), Some(&module_config_digest(WEB)));
}

#[test]
fn zut_resolved_module_config_snapshot_retains_absent_previous_key() {
    let previous = r#"{"packages/gone/tsconfig.json":"old"}"#;
    let snapshot = resolved_module_config_snapshot(&web_context(WEB), Some(previous));
    let entries = parse_module_config_snapshot(Some(&snapshot));
    assert_eq!(entries.get("packages/gone/tsconfig.json").map(String::as_str), Some("absent"));
}

fn go_fixture(tools_mod: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/app\n\ngo 1.21\n\nrequire example.com/app/tools v0.0.0\n\nreplace example.com/app/tools => ./tools\n");
    ctx.add_file("main.go", "package main\nimport (\"example.com/app/pkg\"; \"example.com/app/tools/greet\")\n");
    ctx.add_file("pkg/util.go", "package pkg\n");
    ctx.add_disk_file("tools/go.mod", tools_mod);
    ctx.add_file("tools/greet/greet.go", "package greet\n");
    ctx.add_disk_file("lib/go.mod", "go 1.21\n");
    ctx.add_file("lib/lib.go", "package lib\n");
    ctx.add_disk_file("docs/go.mod", "module example.com/docs\n");
    ctx
}

#[test]
fn zut_resolved_go_fixture_matches_fork_stamp() {
    let ctx = go_fixture("module example.com/app/tools\n\ngo 1.21\n");
    let expected = BTreeMap::from([
        ("Cargo.toml", "absent"),
        ("build/compile_commands.json", "absent"),
        ("cmake-build-debug/compile_commands.json", "absent"),
        ("cmake-build-release/compile_commands.json", "absent"),
        ("compile_commands.json", "absent"),
        ("out/compile_commands.json", "absent"),
        ("go.mod", "f1dcc2e54bf34dda"),
        ("jsconfig.json", "absent"),
        ("tools/go.mod", "2d7699e22710707f"),
        ("tsconfig.base.json", "absent"),
        ("tsconfig.json", "absent"),
    ]);
    assert_eq!(resolved_module_config_snapshot(&ctx, None), serde_json::to_string(&expected).unwrap());
}

#[test]
fn zut_resolved_go_module_path_edit_changes_nested_key() {
    let before = resolved_module_config_snapshot(&go_fixture("module example.com/app/tools\n\ngo 1.21\n"), None);
    let after = resolved_module_config_snapshot(&go_fixture("module example.com/app/tools/v2\n\ngo 1.21\n"), Some(&before));
    assert_eq!(changed_module_configs(Some(&before), &after), ["tools/go.mod"]);
    assert_eq!(parse_module_config_snapshot(Some(&after)).get("tools/go.mod").map(String::as_str), Some("aa744be6232f6230"));
}

#[test]
fn zut_resolved_go_version_and_require_edits_do_not_change_digest() {
    let before = resolved_module_config_snapshot(&go_fixture("module example.com/app/tools\n\ngo 1.21\n"), None);
    let after = resolved_module_config_snapshot(&go_fixture("module example.com/app/tools\n\ngo 1.22\nrequire example.com/other v1.0.0\n"), Some(&before));
    assert_eq!(parse_module_config_snapshot(Some(&after)).get("tools/go.mod").map(String::as_str), Some("2d7699e22710707f"));
    assert!(changed_module_configs(Some(&before), &after).is_empty());
}

#[test]
fn zut_resolved_go_root_is_absent_when_no_go_mod_exists() {
    let snapshot = resolved_module_config_snapshot(&MemoryContext::default(), None);
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)).get("go.mod").map(String::as_str), Some("absent"));
}

#[test]
fn zut_resolved_go_module_under_testdata_is_keyed() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("testdata/m/go.mod", "module example.com/testdata\n");
    ctx.add_file("testdata/m/a.go", "package m\n");
    let snapshot = resolved_module_config_snapshot(&ctx, None);
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)).get("testdata/m/go.mod").map(String::as_str), Some("c1d7c2409f8e9a9a"));
}

#[test]
fn zut_resolved_go_root_without_module_directive_hashes_empty() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "go 1.21\n");
    let snapshot = resolved_module_config_snapshot(&ctx, None);
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)).get("go.mod").map(String::as_str), Some("e3b0c44298fc1c14"));
}
