// codechi:test rit
use super::resolve_uikit::resolve_uikit;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use ::shared::NodeKind;

#[test]
fn suffixes_require_their_conventional_kinds_and_carry_the_source_confidence() {
    for (name, kind, confidence) in [
        ("HomeViewController", NodeKind::Class, 0.85),
        ("HomeView", NodeKind::Class, 0.8),
        ("PhotoCell", NodeKind::Class, 0.85),
        ("ListDelegate", NodeKind::Protocol, 0.8),
        ("ListDataSource", NodeKind::Protocol, 0.8),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_node(target(name, kind, "App/Lib.swift"));
        assert_eq!(
            resolve_uikit(&reference(name), &ctx).unwrap().confidence,
            confidence
        );
    }
    let mut ctx = MemoryContext::default();
    ctx.add_node(target("ListDelegate", NodeKind::Class, "App/Lib.swift"));
    assert!(resolve_uikit(&reference("ListDelegate"), &ctx).is_none());
}
