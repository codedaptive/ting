// codechi:test zut
use std::collections::BTreeMap;

use super::scope_file_changed::scope_file_changed;

type Blobs = &'static [(&'static str, &'static str)];

fn files(entries: Blobs) -> BTreeMap<String, String> {
    entries.iter().map(|(path, blob)| (path.to_string(), blob.to_string())).collect()
}

#[test]
fn scope_file_changed_is_true_when_a_scope_file_differs_between_parent_and_commit() {
    #[rustfmt::skip]
    let rows: [(&str, Blobs, Blobs, bool); 8] = [
        ("a nested .gitignore added", &[("a.rs", "1")], &[("a.rs", "1"), ("sub/.gitignore", "2")], true),
        ("a nested .gitignore removed", &[("a.rs", "1"), ("sub/.gitignore", "2")], &[("a.rs", "1")], true),
        ("a nested .gitignore with another blob", &[("sub/.gitignore", "2")], &[("sub/.gitignore", "3")], true),
        ("the root .gitignore changed", &[(".gitignore", "1")], &[(".gitignore", "2")], true),
        ("ccting.json changed", &[("ccting.json", "1")], &[("ccting.json", "2")], true),
        ("only a source file changed", &[("a.rs", "1"), (".gitignore", "5")], &[("a.rs", "2"), (".gitignore", "5")], false),
        ("identical maps", &[("a.rs", "1"), ("sub/.gitignore", "2")], &[("a.rs", "1"), ("sub/.gitignore", "2")], false),
        ("a .gitignore under the data folder", &[], &[(".ccting/sub/.gitignore", "1")], false),
    ];
    for (row, parent, commit, want) in rows {
        assert_eq!(scope_file_changed(&files(parent), &files(commit)), want, "{row}");
    }
}
