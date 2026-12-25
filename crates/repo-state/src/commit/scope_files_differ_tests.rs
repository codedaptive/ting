// codechi:test zut
use std::collections::BTreeMap;

use super::scope_files_differ::scope_files_differ;

fn files(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    entries.iter().map(|(path, blob)| (path.to_string(), blob.to_string())).collect()
}

#[test]
fn scope_files_differ_when_the_top_config_or_gitignore_blob_differs() {
    #[rustfmt::skip]
    let rows: [(&str, &[(&str, &str)], &[(&str, &str)], bool); 7] = [
        ("no scope files at either", &[("a.rs", "1")], &[("a.rs", "2")], false),
        ("the same scope files", &[("ccting.json", "1"), (".gitignore", "2")], &[("ccting.json", "1"), (".gitignore", "2")], false),
        ("the config file changed", &[("ccting.json", "1")], &[("ccting.json", "9")], true),
        (".gitignore changed", &[(".gitignore", "1")], &[(".gitignore", "9")], true),
        (".gitignore appears", &[(".gitignore", "1")], &[], true),
        ("the config file leaves", &[], &[("ccting.json", "1")], true),
        ("a nested .gitignore changed: not a top scope file", &[("src/.gitignore", "1")], &[("src/.gitignore", "2")], false),
    ];
    for (row, commit, parent, expected) in rows {
        assert_eq!(scope_files_differ(&files(commit), &files(parent)), expected, "{row}");
    }
}
