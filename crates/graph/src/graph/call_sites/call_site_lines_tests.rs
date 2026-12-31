// codechi:test zit
use ::shared::EdgeKind;
use crate::graph::call_sites::call_site_lines;
use crate::graph::test_support::edge;

#[test]
fn call_site_lines_are_sorted_unique_and_positive() {
    let edges = vec![
        edge("a", "b", EdgeKind::Calls, Some(14)),
        edge("a", "b", EdgeKind::Calls, None),
        edge("a", "b", EdgeKind::Calls, Some(10)),
        edge("a", "b", EdgeKind::Calls, Some(0)),
        edge("a", "b", EdgeKind::Calls, Some(9)),
        edge("a", "b", EdgeKind::References, Some(10)),
    ];
    assert_eq!(call_site_lines(&edges), vec![9, 10, 14]);
    assert!(call_site_lines(&[]).is_empty());
}
