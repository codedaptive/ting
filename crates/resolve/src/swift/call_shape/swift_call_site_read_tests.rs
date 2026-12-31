// codechi:test rit
use super::swift_call_kind::SwiftCallKind;
use super::swift_call_site::SwiftCallSite;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn ctx() -> MemoryContext {
    let mut c = MemoryContext::default();
    c.add_file(
        "A.swift",
        "class Leaf: Base {\n  func f() { self.g() }\n}\n",
    );
    let mut leaf = node(
        "1",
        NodeKind::Class,
        "Leaf",
        "Leaf",
        "A.swift",
        Language::Swift,
        1,
    );
    leaf.end_line = 3;
    c.add_node(leaf);
    c
}

fn at(name: &str, kind: EdgeKind, language: Language) -> UnresolvedRef {
    uref("f", name, kind.into(), "A.swift", language, 2)
}

#[test]
fn a_swift_call_reads_its_shape_and_the_types_around_it() {
    let ctx = ctx();
    let r = at("g", EdgeKind::Calls, Language::Swift);
    let site = SwiftCallSite::read(&r, &ctx);
    assert_eq!(site.call.map(|c| c.kind), Some(SwiftCallKind::OnSelf));
    assert_eq!(
        site.hierarchy,
        [("Leaf".to_string(), 0), ("Base".to_string(), 1)]
    );
}

#[test]
fn another_language_another_kind_or_a_dotted_name_reads_no_site() {
    let ctx = ctx();
    for r in [
        at("g", EdgeKind::Calls, Language::Kotlin),
        at("g", EdgeKind::References, Language::Swift),
        at("self.g", EdgeKind::Calls, Language::Swift),
    ] {
        let site = SwiftCallSite::read(&r, &ctx);
        assert!(site.call.is_none() && site.hierarchy.is_empty());
    }
}
