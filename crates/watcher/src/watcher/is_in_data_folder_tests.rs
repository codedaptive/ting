// codechi:test zut
use super::is_in_data_folder::is_in_data_folder;

#[test]
fn data_folder_component_at_any_depth() {
    // (path, in the data folder for ".ccting", for "cg-alt")
    let rows = vec![
        (".ccting/.gitignore", true, true),
        (".ccting/ccting.db", true, true),
        (".ccting/x", true, true),
        (".ccting-wsl/x", true, true),
        ("a/.ccting-wsl/x", true, true),
        (".ccting-win", true, true),
        (".codegraph/x", true, true),
        (".codegraph-wsl/x", true, true),
        ("cg-alt/x.rs", false, true),
        ("sub/cg-alt/x.rs", false, true),
        ("src/cg-alt.rs", false, false),
        ("src/a.rs", false, false),
        (".gitignore", false, false),
        ("ccting/x.rs", false, false),
        (".cctingx/a", false, false),
        (".git/index", false, false),
    ];
    for (rel, default, alt) in rows {
        assert_eq!(is_in_data_folder(rel, ".ccting"), default, "{rel} under .ccting");
        assert_eq!(is_in_data_folder(rel, "cg-alt"), alt, "{rel} under cg-alt");
    }
}
