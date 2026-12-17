// codechi:test zut
use super::parse_target_paths::parse_target_paths;

#[test]
fn lib_and_bin_paths_are_read_from_their_tables() {
    let toml = "[package]\npath = \"no\"\n[lib]\npath = \"src\\core.rs\" # the core\n[[bin]]\nname = \"rg\"\npath = \"crates/core/main.rs\"\n[[bin]]\npath = 'b.rs'\n";
    let paths = parse_target_paths(toml);
    assert_eq!(paths.lib.as_deref(), Some("src/core.rs"));
    assert_eq!(paths.bins, ["crates/core/main.rs", "b.rs"]);
}

/// Fork 4fdda779: example, test and bench paths retain manifest order alongside library and binary paths.
#[test]
fn example_test_and_bench_paths_are_other_targets_in_manifest_order() {
    let toml = "[package]\nname = \"app\"\n[lib]\npath = \"src/core.rs\"\n[[example]]\nname = \"x\"\npath = \"demos/x.rs\"\n[[bin]]\npath = \"tools/main.rs\"\n[[test]]\npath = \"src/it.rs\"\n[[bench]]\npath = \"perf/run.rs\"\n";
    let paths = parse_target_paths(toml);
    assert_eq!(paths.others, ["demos/x.rs", "src/it.rs", "perf/run.rs"]);
    assert_eq!(paths.lib.as_deref(), Some("src/core.rs"));
    assert_eq!(paths.bins, ["tools/main.rs"]);
}
