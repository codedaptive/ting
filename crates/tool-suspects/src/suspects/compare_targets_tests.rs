// codechi:test zit
use super::*;
use std::cmp::Ordering;

fn target(score: u32, edge_count: usize, qualified: &str, id: &str) -> Suspect {
    Suspect {
        target_id: id.into(),
        target_name: "f".into(),
        target_qualified_name: qualified.into(),
        target_kind: "method".into(),
        target_file: "f.rs".into(),
        target_line: 1,
        language: "rust".into(),
        flags: Vec::new(),
        definitions: 1,
        score,
        edge_count,
        edges: Vec::new(),
    }
}

#[test]
fn score_then_edge_count_descending() {
    assert_eq!(compare_targets(&target(4, 1, "z", "z"), &target(3, 9, "a", "a")), Ordering::Less);
    assert_eq!(compare_targets(&target(3, 1, "a", "a"), &target(3, 2, "z", "z")), Ordering::Greater);
}

#[test]
fn qualified_name_in_utf16_order_then_id() {
    assert_eq!(compare_targets(&target(1, 1, "\u{1F600}", "z"), &target(1, 1, "\u{FF61}", "a")), Ordering::Less);
    assert_eq!(compare_targets(&target(1, 1, "q", "b"), &target(1, 1, "q", "a")), Ordering::Greater);
}
