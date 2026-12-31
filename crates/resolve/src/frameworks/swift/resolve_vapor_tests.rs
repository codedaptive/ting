// codechi:test rit
use super::resolve_vapor::resolve_vapor;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_pascal_model_precedes_middleware_but_a_struct_can_reach_the_middleware_branch() {
    for (kind, confidence) in [(NodeKind::Class, 0.75), (NodeKind::Struct, 0.8)] {
        let mut ctx = MemoryContext::default();
        ctx.add_node(target("AuthMiddleware", kind, "App/Middleware/Auth.swift"));
        let mut r = reference("AuthMiddleware");
        assert_eq!(resolve_vapor(&r, &ctx).unwrap().confidence, confidence);
        r.language = Language::Rust;
        assert!(resolve_vapor(&r, &ctx).is_none());
    }
}

#[test]
fn zut_model_name_requires_full_ascii_pascal_case_with_two_letters() {
    let mut ctx = MemoryContext::default();
    for name in ["Ab", "A", "Ab1", "Éclair"] {
        ctx.add_node(target(name, NodeKind::Class, "App/Models/Thing.swift"));
    }
    assert!(resolve_vapor(&reference("Ab"), &ctx).is_some());
    for name in ["A", "Ab1", "Éclair"] {
        assert!(resolve_vapor(&reference(name), &ctx).is_none(), "{name}");
    }
}
