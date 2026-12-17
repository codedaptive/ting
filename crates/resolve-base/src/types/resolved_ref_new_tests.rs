// codechi:test zit
//! `ResolvedRef::new` fills only what a plain resolution has.

use super::{ResolvedBy, ResolvedRef};
use crate::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

#[test]
fn a_plain_resolution_has_no_extras() {
    let r = uref(
        "from",
        "foo",
        EdgeKind::Calls.into(),
        "a.ts",
        Language::Typescript,
        3,
    );
    let resolved = ResolvedRef::new(&r, "target", 0.9, ResolvedBy::ExactMatch);
    assert_eq!(resolved.original, r);
    assert_eq!(resolved.target_node_id, "target");
    assert_eq!(resolved.confidence, 0.9);
    assert_eq!(resolved.resolved_by, ResolvedBy::ExactMatch);
    assert!(resolved.edge_kind.is_none() && resolved.metadata.is_none());
    assert!(!resolved.by_name && resolved.also_targets.is_empty());
}
