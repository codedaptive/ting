// codechi:test zut
use crate::done::lineage::compare_hits;
use crate::done::RuleOutcome::{Fail, Pass};

#[test]
fn zut_compare_hits() {
    for (case, ting, expected, outcome) in [
        (
            "tied hits may move",
            r#"{"results":[{"node":{"name":"A"},"score":5},{"node":{"name":"B"},"score":5}]}"#,
            r#"{"results":[{"node":{"name":"B"},"score":5},{"node":{"name":"A"},"score":5}]}"#,
            Some(Pass),
        ),
        (
            "full precision",
            r#"{"results":[{"node":{"name":"A"},"score":118.25394356979115}]}"#,
            r#"{"results":[{"node":{"name":"A"},"score":118.25411394514629}]}"#,
            Some(Fail("hit order matches; #1 A ting 118.25394356979115 expected 118.25411394514629 rel 1.4e-6".into())),
        ),
        (
            "scores changed hands",
            r#"{"results":[{"node":{"name":"A"},"score":5},{"node":{"name":"B"},"score":4}]}"#,
            r#"{"results":[{"node":{"name":"B"},"score":5},{"node":{"name":"A"},"score":4}]}"#,
            Some(Fail("hit order differs: ting A, B / expected B, A; #1 A ting 5 expected 4 rel 2.5e-1; #2 B ting 4 expected 5 rel 2.0e-1".into())),
        ),
        (
            "other member differs",
            r#"{"results":[],"total":1}"#,
            r#"{"results":[],"total":2}"#,
            None,
        ),
        (
            "missing hit",
            r#"{"results":[{"score":5}]}"#,
            r#"{"results":[]}"#,
            None,
        ),
        (
            "unequal scores cannot move with their hits",
            r#"{"results":[{"node":{"name":"A"},"score":5},{"node":{"name":"B"},"score":4}]}"#,
            r#"{"results":[{"node":{"name":"B"},"score":4},{"node":{"name":"A"},"score":5}]}"#,
            Some(Fail("hit order differs: ting A, B / expected B, A".into())),
        ),
        (
            "hit key order differs",
            r#"{"results":[{"node":{"name":"A","kind":"f"},"score":5}]}"#,
            r#"{"results":[{"node":{"kind":"f","name":"A"},"score":5}]}"#,
            None,
        ),
        (
            "member order differs",
            r#"{"total":1,"results":[]}"#,
            r#"{"results":[],"total":1}"#,
            None,
        ),
        (
            "tied swap beside a score difference",
            r#"{"results":[{"node":{"name":"A"},"score":5},{"node":{"name":"B"},"score":5},{"node":{"name":"C"},"score":3}]}"#,
            r#"{"results":[{"node":{"name":"B"},"score":5},{"node":{"name":"A"},"score":5},{"node":{"name":"C"},"score":2}]}"#,
            Some(Fail("hit order matches; #3 C ting 3 expected 2 rel 5.0e-1".into())),
        ),
    ] {
        assert_eq!(compare_hits(ting, expected), outcome, "{case}");
    }
}
