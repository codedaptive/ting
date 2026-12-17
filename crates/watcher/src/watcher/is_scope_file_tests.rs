// codechi:test zut
use ::source_files::PROJECT_CONFIG_FILENAME;

use super::is_scope_file::is_scope_file;

#[test]
fn scope_files_by_name() {
    let backup = format!("{PROJECT_CONFIG_FILENAME}.bak");
    let nested = format!("a/{PROJECT_CONFIG_FILENAME}");
    // (path, a scope file for ".ccting", for "cg-alt")
    let rows = [
        (".git/info/exclude", true, true),
        (PROJECT_CONFIG_FILENAME, true, true),
        (".gitignore", true, true),
        ("src/nested/.gitignore", true, true),
        ("cg-alt/.gitignore", true, false),
        ("src/a.rs", false, false),
        (backup.as_str(), false, false),
        (nested.as_str(), false, false),
        (".gitignore.orig", false, false),
        ("x.gitignore", false, false),
        (".codegraph/.gitignore", false, false),
        (".codegraph-win/.gitignore", false, false),
        (".ccting/.gitignore", false, false),
        (".ccting-wsl/.gitignore", false, false),
    ];
    for (rel, default, alt) in rows {
        assert_eq!(is_scope_file(rel, ".ccting"), default, "{rel} under .ccting");
        assert_eq!(is_scope_file(rel, "cg-alt"), alt, "{rel} under cg-alt");
    }
}
