// codechi:test rit
use std::collections::HashSet;

use shared::{EdgeKind, ReferenceKind};

use super::every_reference_kind::every_reference_kind;

#[test]
fn names_each_edge_kind_and_function_ref_once() {
    let kinds = every_reference_kind();
    let distinct: HashSet<_> = kinds.iter().copied().collect();
    assert_eq!(distinct.len(), kinds.len());
    assert_eq!(kinds.len(), EdgeKind::ALL.len() + 1);
    assert!(distinct.contains(&ReferenceKind::FunctionRef));
    assert!(distinct.contains(&ReferenceKind::Edge(EdgeKind::Calls)));
    assert!(distinct.contains(&ReferenceKind::Edge(EdgeKind::Imports)));
}
