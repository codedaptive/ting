// codechi:test zut
use std::collections::BTreeSet;

use super::visible_held::visible_held;

#[test]
fn visible_held_removes_paths_held_above() {
    let rows: [(&str, &[&[&str]], &[&[&str]]); 4] = [
        (
            "four levels",
            &[&["a"], &["a", "d"], &["b", "c"], &["a", "b"]],
            &[&["a"], &["d"], &["b", "c"], &[]],
        ),
        ("hidden past an empty level", &[&["a"], &[], &["a", "b"]], &[&["a"], &[], &["b"]]),
        ("single level", &[&["a", "b"]], &[&["a", "b"]]),
        ("no levels", &[], &[]),
    ];
    for (case, held, expected) in rows {
        assert_eq!(visible_held(sets(held)), sets(expected), "{case}");
    }
}

fn sets(levels: &[&[&str]]) -> Vec<BTreeSet<String>> {
    levels.iter().map(|level| level.iter().map(|path| path.to_string()).collect()).collect()
}
