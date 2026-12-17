// codechi:test zit
use super::*;
use std::cmp::Ordering;

fn edge(score: u32, file: &str, line: Option<u32>, id: &str) -> (u32, SuspectEdge) {
    let edge = SuspectEdge {
        caller_id: id.into(),
        caller_name: "c".into(),
        caller_file: file.into(),
        line,
        ref_name: None,
        resolved_by: "fuzzy".into(),
        confidence: 1.0,
        flags: Vec::new(),
    };
    (score, edge)
}

#[test]
fn higher_score_first_then_file() {
    assert_eq!(compare_edges(&edge(3, "z", Some(1), "z"), &edge(1, "a", Some(1), "a")), Ordering::Less);
    assert_eq!(compare_edges(&edge(1, "b", Some(1), "a"), &edge(1, "a", Some(9), "z")), Ordering::Greater);
}

#[test]
fn line_ascending_with_none_last_then_id() {
    assert_eq!(compare_edges(&edge(1, "a", Some(2), "a"), &edge(1, "a", Some(10), "a")), Ordering::Less);
    assert_eq!(compare_edges(&edge(1, "a", None, "a"), &edge(1, "a", Some(u32::MAX), "z")), Ordering::Greater);
    assert_eq!(compare_edges(&edge(1, "a", Some(1), "b"), &edge(1, "a", Some(1), "a")), Ordering::Greater);
    assert_eq!(compare_edges(&edge(1, "a", None, "x"), &edge(1, "a", None, "x")), Ordering::Equal);
}
