// codechi:test zut
use std::collections::{BTreeMap, BTreeSet};

use super::moved_between::moved_between;

#[test]
fn a_path_moved_when_its_blob_differs_or_it_appears_or_goes() {
    let map = |rows: &[(&str, &str)]| -> BTreeMap<String, String> {
        rows.iter().map(|(path, blob)| (path.to_string(), blob.to_string())).collect()
    };
    for (case, then, now, expected) in [
        ("same", map(&[("a.rs", "1")]), map(&[("a.rs", "1")]), vec![]),
        ("changed", map(&[("a.rs", "1")]), map(&[("a.rs", "2")]), vec!["a.rs"]),
        ("added", map(&[]), map(&[("b.rs", "1")]), vec!["b.rs"]),
        ("deleted", map(&[("c.rs", "1")]), map(&[]), vec!["c.rs"]),
        (
            "mixed",
            map(&[("a.rs", "1"), ("c.rs", "3"), ("keep.rs", "k")]),
            map(&[("a.rs", "2"), ("b.rs", "1"), ("keep.rs", "k")]),
            vec!["a.rs", "b.rs", "c.rs"],
        ),
    ] {
        let expected: BTreeSet<String> = expected.into_iter().map(str::to_string).collect();
        assert_eq!(moved_between(&then, &now), expected, "{case}");
    }
}
