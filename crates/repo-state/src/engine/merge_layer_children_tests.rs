// codechi:test zut
use super::merge_layer_children::merge_layer_children;
use ::shared::EntryKind::{Directory, File};

#[test]
fn merge_layer_children_selects_by_relative_path_and_directory_suffix() {
    let rows = [
        (
            "",
            vec![("a.rs", File), ("out", Directory)],
            vec![("a.rs", File), ("out", Directory), ("out_new", Directory), ("gone.rs", File)],
            vec![("a.rs", File), ("out", Directory), ("out_new", Directory)],
        ),
        (
            "src",
            vec![("lib", Directory), ("out", File)],
            vec![("new", Directory), ("gone", File)],
            vec![("out", File), ("new", Directory)],
        ),
    ];
    for (rel, disk, commit, expected) in rows {
        let actual = merge_layer_children(
            rel,
            disk,
            commit,
            |entry| *entry,
            |path| !path.starts_with("out") && !matches!(path, "src/lib/" | "src/new/"),
        );
        assert_eq!(actual, expected, "{rel:?}");
    }
}
