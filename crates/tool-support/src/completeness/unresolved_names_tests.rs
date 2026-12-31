// codechi:test zut
use super::unresolved_names;

#[test]
fn zut_unresolved_names_rank_only_matching_names_by_failed_reference_count() {
    let cases = [
        ("zero count", vec!["a", "b"], vec![("b", "calls")], vec!["b"]),
        (
            "highest first",
            vec!["a", "b"],
            vec![("a", "calls"), ("b", "calls"), ("b", "calls")],
            vec!["b", "a"],
        ),
        (
            "ties in name order, counting an identical full name and tail once",
            vec!["z", "a"],
            vec![("a", "calls"), ("util.z", "calls")],
            vec!["z", "a"],
        ),
        ("no names", vec![], vec![("a", "calls")], vec![]),
        ("no references", vec!["a"], vec![], vec![]),
        ("tail", vec!["greet"], vec![("util.greet", "calls")], vec!["greet"]),
        ("import stem", vec!["b"], vec![("package:app/b.dart", "imports")], vec!["b"]),
        (
            "full name",
            vec!["LiteralStrategy::is_match"],
            vec![("LiteralStrategy::is_match", "calls")],
            vec!["LiteralStrategy::is_match"],
        ),
        (
            "one reference matches both names",
            vec!["util.greet", "greet"],
            vec![("util.greet", "calls")],
            vec!["util.greet", "greet"],
        ),
    ];
    let mut failures = Vec::new();
    for (case, names, references, expected) in cases {
        let actual = unresolved_names(&names, references);
        if actual != expected {
            failures.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
