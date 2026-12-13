use std::collections::{BTreeMap, BTreeSet};

use crate::done::overlay::restamped_paths;

fn stamps(rows: &[(&str, &str, &str)]) -> BTreeMap<String, (String, String)> {
    rows.iter().map(|(path, at, hash)| (path.to_string(), (at.to_string(), hash.to_string()))).collect()
}

fn zut_restamped_paths() {
    let before = stamps(&[("src/m1.rs", "1", "a"), ("src/m2.rs", "1", "b"), ("src/m3.rs", "1", "c"), ("src/m4.rs", "1", "d")]);
    for (case, after, want) in [
        ("nothing moved", stamps(&[("src/m1.rs", "1", "a"), ("src/m2.rs", "1", "b"), ("src/m3.rs", "1", "c"),
            ("src/m4.rs", "1", "d")]), vec![]),
        ("added, removed, restamped and rehashed",
            stamps(&[("src/added.rs", "2", "e"), ("src/m1.rs", "2", "a"), ("src/m2.rs", "1", "x"), ("src/m4.rs", "1", "d")]),
            vec!["src/added.rs", "src/m1.rs", "src/m2.rs", "src/m3.rs"]),
    ] {
        let want: BTreeSet<String> = want.into_iter().map(String::from).collect();
        assert_eq!(restamped_paths(&before, &after), want, "{case}");
    }
}

case_table! {
    zut_restamped_paths,
}
