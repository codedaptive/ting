// codechi:test zut
use std::collections::HashMap;

use super::files_still_to_do::files_still_to_do;

#[test]
fn files_still_to_do_preserves_candidate_order() {
    let candidates = ["z", "a", "b"].map(String::from);
    let disk = HashMap::from([("z", "one"), ("a", "two")]);
    let hash = |path: &str| disk.get(path).map(|s| s.to_string());
    for (case, rows, finished, expected) in [
        ("nothing written", vec![], false, vec!["z", "a", "b"]),
        ("matching", vec![("a", "two")], false, vec!["z", "b"]),
        ("changed", vec![("z", "old")], false, vec!["z", "a", "b"]),
        ("finished", vec![], true, vec![]),
        ("unreadable", vec![("b", "three")], false, vec!["z", "a", "b"]),
    ] {
        let written = rows.into_iter().map(|(p, h)| (p.to_owned(), h.to_owned())).collect();
        assert_eq!(files_still_to_do(&candidates, &written, &hash, finished), expected, "{case}");
    }
}
