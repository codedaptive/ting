// codechi:test zit
//! `TraversalOptions::default` is the fork's DEFAULT_OPTIONS.

use crate::graph::traversal::TraversalDirection;
use crate::graph::traversal::TraversalOptions;

#[test]
fn defaults_match_the_fork() {
    let o = TraversalOptions::default();
    assert_eq!(o.max_depth, None);
    assert!(o.edge_kinds.is_empty() && o.node_kinds.is_empty());
    assert_eq!(o.direction, TraversalDirection::Outgoing);
    assert_eq!(o.limit, 1000);
    assert!(o.include_start);
}
