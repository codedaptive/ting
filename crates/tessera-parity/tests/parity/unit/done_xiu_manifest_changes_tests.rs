use crate::done::xiu::manifest_changes;

fn zut_manifest_changes() {
    let before = "aaa  src/lib.rs\nbbb  src/shapes.rs\nccc  .git/index\n";
    for (case, after, want) in [
        ("same", before, (vec![], vec![], vec![])),
        ("one changed", "aaa  src/lib.rs\nbbx  src/shapes.rs\nccc  .git/index\n", (vec![], vec!["src/shapes.rs"], vec![])),
        (
            "added, changed and removed",
            "aaa  src/lib.rs\nccx  .git/index\nddd  src/new.rs\n",
            (vec!["src/new.rs"], vec![".git/index"], vec!["src/shapes.rs"]),
        ),
        ("binary mode marks", "aaa *src/lib.rs\nbbb *src/shapes.rs\nccc *.git/index\n", (vec![], vec![], vec![])),
        ("empty after", "", (vec![], vec![], vec![".git/index", "src/lib.rs", "src/shapes.rs"])),
    ] {
        let owned = |paths: Vec<&str>| paths.into_iter().map(String::from).collect::<Vec<_>>();
        assert_eq!(manifest_changes(before, after), (owned(want.0), owned(want.1), owned(want.2)), "{case}");
    }
}

case_table! {
    zut_manifest_changes,
}
