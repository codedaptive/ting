use resolve_base_snapshot::{
    changed_module_configs, module_config_digest, module_config_snapshot,
    parse_module_config_snapshot,
};
use resolve_base_model::context::MemoryContext;
use resolve_base_model::test_support::DiskFake;
use std::collections::BTreeMap;

const ROOT: &str = r#"{"extends":"./tsconfig.base.json"}"#;
const BASE: &str = r#"{"extends":"../shared/base.json"}"#;
const SHARED: &str = r#"{"compilerOptions":{"paths":{"@shared/*":["src/*"]}}}"#;

#[test]
fn zut_go_mod_root_snapshot_marks_legacy_snapshot_as_changed() {
    let ctx = DiskFake::new("/w/project", &[("go.mod", "module example.com/app\n".into())], &[]);
    let previous = r#"{"jsconfig.json":"absent","tsconfig.base.json":"absent","tsconfig.json":"absent"}"#;
    let now = module_config_snapshot(&ctx, Some(previous));
    assert_eq!(changed_module_configs(Some(previous), &now), ["go.mod"]);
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

mod cargo;

pub(crate) use cargo::{cargo_fixture, cargo_fixture_stamp, CARGO_CORE, CARGO_ROOT};
