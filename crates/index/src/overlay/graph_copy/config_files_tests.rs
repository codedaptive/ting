// codechi:test zut
use std::collections::BTreeSet;

use super::config_files::config_files;

#[test]
fn only_module_configuration_files_by_their_last_segment_are_kept() {
    let paths: Vec<String> = ["Cargo.toml", "crates/a/Cargo.toml", "go.mod", "web/tsconfig.json", "app/jsconfig.json",
        "build/compile_commands.json", "tsconfig.base.json", "src/lib.rs", "Cargo.toml.bak", "docs/go.mod.md"]
        .into_iter().map(str::to_string).collect();
    let expected: BTreeSet<String> = ["Cargo.toml", "crates/a/Cargo.toml", "go.mod", "web/tsconfig.json",
        "app/jsconfig.json", "build/compile_commands.json", "tsconfig.base.json"]
        .into_iter().map(str::to_string).collect();
    assert_eq!(config_files(&paths), expected);
}
