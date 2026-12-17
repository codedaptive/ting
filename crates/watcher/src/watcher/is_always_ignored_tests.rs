// codechi:test zut
use super::is_always_ignored::is_always_ignored;

#[test]
fn git_and_data_folders_at_any_depth() {
    // (path, ignored for ".ccting", for "cg-alt")
    let rows = vec![
        (".git", true, true),
        (".git/index", true, true),
        ("sub/.git/HEAD", true, true),
        (".ccting/.gitignore", true, true),
        (".ccting/ccting.db", true, true),
        (".ccting/x", true, true),
        (".ccting-wsl/x", true, true),
        ("a/.ccting-wsl/x", true, true),
        (".ccting-win", true, true),
        (".codegraph/x", true, true),
        (".codegraph-wsl/x", true, true),
        ("cg-alt/x.rs", false, true),
        ("src/cg-alt.rs", false, false),
        ("src/a.rs", false, false),
        (".gitignore", false, false),
        (".github/workflows/ci.yml", false, false),
        ("ccting/x.rs", false, false),
        (".cctingx/a", false, false),
    ];
    for (rel, default, alt) in rows {
        assert_eq!(is_always_ignored(rel, ".ccting"), default, "{rel} under .ccting");
        assert_eq!(is_always_ignored(rel, "cg-alt"), alt, "{rel} under cg-alt");
    }
}
