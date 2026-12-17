// codechi:test zit
use super::call_site_location;
use ::shared::NodeKind;
use crate::handlers::test_graph::edge;
use crate::handlers::test_graph::symbol;
use ::shared::EdgeKind;

#[test]
fn sites_are_sorted_distinct_and_positive() {
    let node = symbol("caller", NodeKind::Function, "caller", "src/caller.rs", 1);
    let edges: Vec<_> = [Some(10), None, Some(9), Some(0), Some(10)].into_iter().map(|line| {
        let mut e = edge("caller", "target", EdgeKind::Calls);
        e.line = line;
        e
    }).collect();
    assert_eq!(call_site_location(&node, &edges), ":9, 10");
}

#[test]
fn busy_locations_show_ten_sites_and_the_remaining_count() {
    let node = symbol("caller", NodeKind::Function, "caller", "src/caller.rs", 1);
    let edges: Vec<_> = (4..=33).map(|line| {
        let mut e = edge("caller", "target", EdgeKind::Calls);
        e.line = Some(line);
        e
    }).collect();
    assert_eq!(call_site_location(&node, &edges), ":4, 5, 6, 7, 8, 9, 10, 11, 12, 13, +20 more");
}

#[test]
fn missing_site_lines_fall_back_to_the_declaration_or_no_suffix() {
    let node = symbol("caller", NodeKind::Function, "caller", "src/caller.rs", 7);
    assert_eq!(call_site_location(&node, &[]), ":7");
    let mut e = edge("caller", "target", EdgeKind::Calls);
    assert_eq!(call_site_location(&node, &[e.clone()]), ":7");
    e.line = Some(0);
    assert_eq!(call_site_location(&node, &[e]), ":7");
    let file = symbol("file", NodeKind::File, "caller.rs", "src/caller.rs", 0);
    assert_eq!(call_site_location(&file, &[]), "");
}
