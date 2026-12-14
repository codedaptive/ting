use super::*;

#[test]
fn zut_snapshot_strict_edit_is_unchanged_but_paths_edit_identifies_parent() {
    let strict = r#"{"compilerOptions":{"strict":true,"paths":{"@shared/*":["src/*"]}}}"#;
    let paths = r#"{"compilerOptions":{"paths":{"@shared/*":["lib/*"]}}}"#;
    let original = MemoryContext::rooted_disk(
        "/w/project",
        &[
            ("tsconfig.json", ROOT.into()),
            ("tsconfig.base.json", BASE.into()),
            ("../shared/base.json", SHARED.into()),
        ],
        &[],
    );
    let strict_edit = MemoryContext::rooted_disk(
        "/w/project",
        &[
            ("tsconfig.json", ROOT.into()),
            ("tsconfig.base.json", BASE.into()),
            ("../shared/base.json", strict.into()),
        ],
        &[],
    );
    let paths_edit = MemoryContext::rooted_disk(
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

pub(crate) const CARGO_ROOT: &str = "[workspace]\nmembers = [\"crates/*\"]\n\n[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\ncore = { path = \"crates/core\" }\n";
pub(crate) const CARGO_CORE: &str = "[package]\nname = \"core\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n";

pub(crate) fn cargo_fixture(root: &str, core: &str) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", root);
    ctx.add_disk_file("crates/core/Cargo.toml", core);
    ctx.add_file("src/main.rs", "fn main() {}\n");
    ctx.add_file("crates/core/src/lib.rs", "pub fn core() {}\n");
    ctx
}

pub(crate) fn cargo_fixture_stamp() -> BTreeMap<&'static str, &'static str> {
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
