// codechi:test zit
use super::innermost::innermost;
use super::span::Span;
use crate::test_support::node;

fn span(id: &str, start: u32, end: u32) -> Span {
    Span {
        node: node(id, "a.rs", "function", ""),
        start,
        end,
    }
}

fn ids(spans: &[Span]) -> Vec<String> {
    let refs: Vec<&Span> = spans.iter().collect();
    innermost(&refs).iter().map(|s| s.node.id.clone()).collect()
}

#[test]
fn nested_member_wins_over_its_containers() {
    assert_eq!(
        ids(&[span("class", 1, 9), span("mid", 2, 8), span("method", 3, 5)]),
        ["method"]
    );
}

#[test]
fn equal_spans_are_both_kept() {
    assert_eq!(
        ids(&[span("outer", 1, 9), span("a", 3, 5), span("b", 3, 5)]),
        ["a", "b"]
    );
}

#[test]
fn a_shared_edge_still_nests() {
    assert_eq!(ids(&[span("outer", 3, 9), span("head", 3, 5)]), ["head"]);
}
