// codechi:test zut
use super::changed_module_configs;

#[test]
fn zut_changed_without_previous_snapshot_is_empty() {
    assert!(changed_module_configs(None, r#"{"tsconfig.json":"abc"}"#).is_empty());
}

#[test]
fn zut_changed_compares_digest_before_first_stamp_and_sorts_now_keys() {
    let was = r#"{"z.json":"old@1","same.json":"same@old","gone.json":"digest","a.json":"old@1"}"#;
    let now = r#"{"z.json":"new@2","same.json":"same@new@extra","a.json":"new","new.json":"present","absent.json":"absent@stamp"}"#;
    assert_eq!(
        changed_module_configs(Some(was), now),
        ["a.json", "new.json", "z.json"]
    );
}

#[test]
fn zut_changed_skips_build_file_segments_when_old_snapshot_has_no_root_cargo() {
    let was = r#"{"nested/Cargo.toml":"old","nested/compile_commands.json":"old"}"#;
    let now = r#"{"Cargo.toml":"new","nested/Cargo.toml":"new","compile_commands.json":"new","nested/compile_commands.json":"new","notCargo.toml":"new","notcompile_commands.json":"new"}"#;
    assert_eq!(
        changed_module_configs(Some(was), now),
        ["notCargo.toml", "notcompile_commands.json"]
    );
}

#[test]
fn zut_changed_includes_build_files_when_old_snapshot_has_root_cargo_even_if_absent() {
    let was = r#"{"Cargo.toml":"absent","nested/Cargo.toml":"old","compile_commands.json":"old"}"#;
    let now = r#"{"Cargo.toml":"new","nested/Cargo.toml":"new","compile_commands.json":"new","nested/compile_commands.json":"new"}"#;
    assert_eq!(
        changed_module_configs(Some(was), now),
        [
            "Cargo.toml",
            "compile_commands.json",
            "nested/Cargo.toml",
            "nested/compile_commands.json"
        ]
    );
}

#[test]
fn zut_changed_invalid_snapshots_parse_as_empty() {
    assert_eq!(
        changed_module_configs(Some("not json"), r#"{"tsconfig.json":"abc"}"#),
        ["tsconfig.json"]
    );
    assert!(changed_module_configs(Some(r#"{"tsconfig.json":"abc"}"#), "not json").is_empty());
}
