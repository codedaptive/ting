// codechi:test rit
use super::gate_framework_language::gate_framework_language;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use crate::name_match::gate_language_match;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn the_cross_family_exception_is_only_for_framework_call_results() {
    let mut ctx = MemoryContext::default();
    let mut rust = target("other", NodeKind::Function, "src/lib.rs");
    rust.language = Language::Rust;
    ctx.add_node(rust.clone());
    let mut r = reference("claimed");
    let found = Some(ResolvedRef::new(&r, &rust.id, 0.8, ResolvedBy::Framework));
    for kind in [EdgeKind::References, EdgeKind::Imports, EdgeKind::Extends] {
        r.reference_kind = ReferenceKind::Edge(kind);
        assert!(gate_framework_language(found.clone(), &r, &ctx).is_none());
    }
    r.reference_kind = ReferenceKind::Edge(EdgeKind::Calls);
    assert!(gate_framework_language(found.clone(), &r, &ctx).is_some());
    assert!(gate_language_match(found, &r, &ctx).is_none());
}
