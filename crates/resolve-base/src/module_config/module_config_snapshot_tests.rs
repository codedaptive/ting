// codechi:test zit
use super::{
    changed_module_configs, module_config_digest, module_config_snapshot,
    parse_module_config_snapshot,
};
use crate::context::MemoryContext;
use crate::test_support::DiskFake;
use std::collections::BTreeMap;

const ROOT: &str = r#"{"extends":"./tsconfig.base.json"}"#;
const BASE: &str = r#"{"extends":"../shared/base.json"}"#;
const SHARED: &str = r#"{"compilerOptions":{"paths":{"@shared/*":["src/*"]}}}"#;

#[test]
fn zut_go_mod_root_snapshot_hashes_module_path_without_previous() {
    let ctx = DiskFake::new("/w/project", &[("go.mod", "module example.com/app\n".into())], &[]);
    let snapshot = module_config_snapshot(&ctx, None);
    let entries = parse_module_config_snapshot(Some(&snapshot));
    assert_eq!(entries.get("go.mod").map(String::as_str), Some("f1dcc2e54bf34dda"));
}

#[test]
fn zut_go_mod_root_snapshot_marks_legacy_snapshot_as_changed() {
    let ctx = DiskFake::new("/w/project", &[("go.mod", "module example.com/app\n".into())], &[]);
    let previous = r#"{"jsconfig.json":"absent","tsconfig.base.json":"absent","tsconfig.json":"absent"}"#;
    let now = module_config_snapshot(&ctx, Some(previous));
    assert_eq!(changed_module_configs(Some(previous), &now), ["go.mod"]);
}

#[test]
fn zut_go_mod_root_snapshot_without_module_line_hashes_empty() {
    let ctx = DiskFake::new("/w/project", &[("go.mod", "go 1.21\n".into())], &[]);
    let snapshot = module_config_snapshot(&ctx, None);
    let entries = parse_module_config_snapshot(Some(&snapshot));
    assert_eq!(entries.get("go.mod").map(String::as_str), Some("e3b0c44298fc1c14"));
}

#[test]
fn zut_snapshot_preserves_stamped_go_module_digests() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/app\n\ngo 1.21\n\nrequire example.com/app/tools v0.0.0\n\nreplace example.com/app/tools => ./tools\n");
    ctx.add_file("main.go", "package main\n");
    ctx.add_file("pkg/util.go", "package pkg\n");
    ctx.add_disk_file("tools/go.mod", "module example.com/app/tools\n\ngo 1.21\n");
    ctx.add_file("tools/greet/greet.go", "package greet\n");
    ctx.add_disk_file("lib/go.mod", "go 1.21\n");
    ctx.add_file("lib/lib.go", "package lib\n");
    ctx.add_disk_file("docs/go.mod", "module example.com/docs\n");
    let previous = r#"{"go.mod":"f1dcc2e54bf34dda","tools/go.mod":"2d7699e22710707f"}"#;
    let now = module_config_snapshot(&ctx, Some(previous));
    let entries = parse_module_config_snapshot(Some(&now));
    assert_eq!(entries.get("go.mod").map(String::as_str), Some("f1dcc2e54bf34dda"));
    assert_eq!(entries.get("tools/go.mod").map(String::as_str), Some("2d7699e22710707f"));
    assert!(changed_module_configs(Some(previous), &now).is_empty());
}

#[test]
fn zut_snapshot_records_the_entire_extends_chain_and_absent_root_candidate() {
    let ctx = DiskFake::new(
        "/w/project",
        &[
            ("tsconfig.json", ROOT.into()),
            ("tsconfig.base.json", BASE.into()),
            ("../shared/base.json", SHARED.into()),
        ],
        &[],
    );
    let snapshot = module_config_snapshot(&ctx, None);
    let expected = BTreeMap::from([
        (
            "../shared/base.json".to_string(),
            module_config_digest(SHARED),
        ),
        ("Cargo.toml".to_string(), "absent".to_string()),
        ("build/compile_commands.json".to_string(), "absent".to_string()),
        ("cmake-build-debug/compile_commands.json".to_string(), "absent".to_string()),
        ("cmake-build-release/compile_commands.json".to_string(), "absent".to_string()),
        ("compile_commands.json".to_string(), "absent".to_string()),
        ("out/compile_commands.json".to_string(), "absent".to_string()),
        ("go.mod".to_string(), "absent".to_string()),
        ("jsconfig.json".to_string(), "absent".to_string()),
        ("tsconfig.base.json".to_string(), module_config_digest(BASE)),
        ("tsconfig.json".to_string(), module_config_digest(ROOT)),
    ]);
    assert_eq!(snapshot, serde_json::to_string(&expected).unwrap());
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)), expected);
}

#[test]
fn zut_snapshot_retains_previous_keys_and_reads_their_current_values() {
    let ctx = DiskFake::new(
        "/w/project",
        &[("packages/x/tsconfig.json", "{}".into())],
        &[],
    );
    let previous = r#"{"packages/x/tsconfig.json":"old","packages/gone/tsconfig.json":"old"}"#;
    let snapshot = module_config_snapshot(&ctx, Some(previous));
    let expected = BTreeMap::from([
        ("Cargo.toml".to_string(), "absent".to_string()),
        ("build/compile_commands.json".to_string(), "absent".to_string()),
        ("cmake-build-debug/compile_commands.json".to_string(), "absent".to_string()),
        ("cmake-build-release/compile_commands.json".to_string(), "absent".to_string()),
        ("compile_commands.json".to_string(), "absent".to_string()),
        ("out/compile_commands.json".to_string(), "absent".to_string()),
        ("go.mod".to_string(), "absent".to_string()),
        ("jsconfig.json".to_string(), "absent".to_string()),
        (
            "packages/gone/tsconfig.json".to_string(),
            "absent".to_string(),
        ),
        (
            "packages/x/tsconfig.json".to_string(),
            "fe44a8cccd89edae".to_string(),
        ),
        ("tsconfig.base.json".to_string(), "absent".to_string()),
        ("tsconfig.json".to_string(), "absent".to_string()),
    ]);
    assert_eq!(snapshot, serde_json::to_string(&expected).unwrap());
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)), expected);
}

#[test]
fn zut_snapshot_strict_edit_is_unchanged_but_paths_edit_identifies_parent() {
    let strict = r#"{"compilerOptions":{"strict":true,"paths":{"@shared/*":["src/*"]}}}"#;
    let paths = r#"{"compilerOptions":{"paths":{"@shared/*":["lib/*"]}}}"#;
    let original = DiskFake::new(
        "/w/project",
        &[
            ("tsconfig.json", ROOT.into()),
            ("tsconfig.base.json", BASE.into()),
            ("../shared/base.json", SHARED.into()),
        ],
        &[],
    );
    let strict_edit = DiskFake::new(
        "/w/project",
        &[
            ("tsconfig.json", ROOT.into()),
            ("tsconfig.base.json", BASE.into()),
            ("../shared/base.json", strict.into()),
        ],
        &[],
    );
    let paths_edit = DiskFake::new(
        "/w/project",
        &[
            ("tsconfig.json", ROOT.into()),
            ("tsconfig.base.json", BASE.into()),
            ("../shared/base.json", paths.into()),
        ],
        &[],
    );
    let before = module_config_snapshot(&original, None);
    let after_strict = module_config_snapshot(&strict_edit, Some(&before));
    let after_paths = module_config_snapshot(&paths_edit, Some(&before));
    assert!(changed_module_configs(Some(&before), &after_strict).is_empty());
    assert_eq!(
        changed_module_configs(Some(&before), &after_paths),
        ["../shared/base.json"]
    );
}

#[test]
fn zut_snapshot_without_configs_contains_ten_absent_root_names() {
    let ctx = DiskFake::new("/w/project", &[], &[]);
    let snapshot = module_config_snapshot(&ctx, None);
    let expected = BTreeMap::from([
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
        snapshot,
        r#"{"Cargo.toml":"absent","build/compile_commands.json":"absent","cmake-build-debug/compile_commands.json":"absent","cmake-build-release/compile_commands.json":"absent","compile_commands.json":"absent","go.mod":"absent","jsconfig.json":"absent","out/compile_commands.json":"absent","tsconfig.base.json":"absent","tsconfig.json":"absent"}"#
    );
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)), expected);
}

pub(super) const CARGO_ROOT: &str = "[workspace]\nmembers = [\"crates/*\"]\n\n[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\ncore = { path = \"crates/core\" }\n";
pub(super) const CARGO_CORE: &str = "[package]\nname = \"core\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n";

pub(super) fn cargo_fixture(root: &str, core: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", root);
    ctx.add_disk_file("crates/core/Cargo.toml", core);
    ctx.add_file("src/main.rs", "fn main() {}\n");
    ctx.add_file("crates/core/src/lib.rs", "pub fn core() {}\n");
    ctx
}

pub(super) fn cargo_fixture_stamp() -> BTreeMap<&'static str, &'static str> {
    // Fork 4fdda779: cargoManifestFields and readCargoWorkspaceCrateMap called from Node,
    // then the compact fields were SHA-256 hashed and truncated to 16 hexadecimal digits.
    BTreeMap::from([
        ("Cargo.toml", "031c8c83a2fd16dd"),
        ("build/compile_commands.json", "absent"),
        ("cmake-build-debug/compile_commands.json", "absent"),
        ("cmake-build-release/compile_commands.json", "absent"),
        ("compile_commands.json", "absent"),
        ("crates/core/Cargo.toml", "69c51ad71b2993a6"),
        ("go.mod", "absent"),
        ("jsconfig.json", "absent"),
        ("out/compile_commands.json", "absent"),
        ("tsconfig.base.json", "absent"),
        ("tsconfig.json", "absent"),
    ])
}

#[test]
fn zut_cargo_snapshot_matches_fork_stamp() {
    let ctx = cargo_fixture(CARGO_ROOT, CARGO_CORE);
    assert_eq!(module_config_snapshot(&ctx, None), serde_json::to_string(&cargo_fixture_stamp()).unwrap());
}

#[test]
fn zut_cargo_snapshot_nested_dependency_changes_nested_digest() {
    let before = module_config_snapshot(&cargo_fixture(CARGO_ROOT, CARGO_CORE), None);
    let edited = format!("{CARGO_CORE}other = \"1\"\n");
    let after = module_config_snapshot(&cargo_fixture(CARGO_ROOT, &edited), Some(&before));
    assert_eq!(changed_module_configs(Some(&before), &after), ["crates/core/Cargo.toml"]);
}

#[test]
fn zut_cargo_snapshot_workspace_member_changes_root_digest() {
    let before = module_config_snapshot(&cargo_fixture(CARGO_ROOT, CARGO_CORE), None);
    let edited = CARGO_ROOT.replace("crates/*", "crates/core");
    let after = module_config_snapshot(&cargo_fixture(&edited, CARGO_CORE), Some(&before));
    assert_eq!(changed_module_configs(Some(&before), &after), ["Cargo.toml"]);
}

#[test]
fn zut_cargo_snapshot_ignores_version_edition_and_profile() {
    let before = module_config_snapshot(&cargo_fixture(CARGO_ROOT, CARGO_CORE), None);
    assert_eq!(before, serde_json::to_string(&cargo_fixture_stamp()).unwrap());
    let root = CARGO_ROOT.replace("version = \"0.1.0\"", "version = \"0.2.0\"\nedition = \"2024\"") + "\n[profile.release]\nopt-level = 3\n";
    let core = CARGO_CORE.replace("version = \"0.1.0\"", "version = \"0.2.0\"\nedition = \"2024\"");
    assert_eq!(module_config_snapshot(&cargo_fixture(&root, &core), None), before);
}

#[test]
fn zut_cargo_snapshot_omits_member_without_package_name() {
    let ctx = cargo_fixture(CARGO_ROOT, "[workspace]\nmembers = []\n");
    let snapshot = module_config_snapshot(&ctx, None);
    let entries = parse_module_config_snapshot(Some(&snapshot));
    assert!(!entries.contains_key("crates/core/Cargo.toml"));
    assert_eq!(entries.len(), 10);
}
