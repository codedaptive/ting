//! `create_edges`: kind promotions, fan-out and the metadata keys.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef};
use ::shared_model::{Edge, EdgeKind, Language, NodeKind, ReferenceKind};
use resolve_gates::create_edges;
use serde_json::json;

fn kinds() -> ::resolve_context_memory::MemoryContext {
    let n = |id: &str, kind, lang| node(id, kind, id, id, "f", lang, 1);
    context_of(vec![
        n("fn", NodeKind::Function, Language::Typescript),
        n("class", NodeKind::Class, Language::Typescript),
        n("struct", NodeKind::Struct, Language::Rust),
        n("iface", NodeKind::Interface, Language::Typescript),
        n("proto", NodeKind::Protocol, Language::Swift),
        n("gotype", NodeKind::Struct, Language::Go),
        n("pasclass", NodeKind::Class, Language::Pascal),
        n("src", NodeKind::Class, Language::Typescript),
        n("srciface", NodeKind::Interface, Language::Typescript),
    ])
}

fn edge_of(kind: ReferenceKind, name: &str, language: Language, from: &str, target: &str) -> Edge {
    let r = uref(from, name, kind, "f", language, 12);
    let resolved = ResolvedRef::new(&r, target, 0.9, ResolvedBy::ExactMatch);
    let ctx = kinds();
    create_edges(&ctx, &[resolved])
        .remove(0)
}

fn calls(name: &str, language: Language, target: &str) -> Edge {
    edge_of(EdgeKind::Calls.into(), name, language, "src", target)
}

#[test]
fn an_edge_runs_from_the_reference_at_its_position_with_the_confidence() {
    let e = calls("fn", Language::Typescript, "fn");
    assert_eq!(
        (e.source.as_str(), e.target.as_str(), e.kind),
        ("src", "fn", EdgeKind::Calls)
    );
    assert_eq!((e.line, e.column), (Some(12), Some(10)));
    let meta = e.metadata.unwrap();
    assert_eq!(meta["confidence"], json!(0.9));
    assert_eq!(meta["resolvedBy"], "exact-match");
    assert_eq!(meta["refName"], "fn");
    assert!(!meta.contains_key("refKind") && !meta.contains_key("fnRef"));
}

#[test]
fn a_call_to_a_class_struct_or_union_becomes_instantiates() {
    for (target, lang) in [("class", Language::Typescript), ("struct", Language::Rust)] {
        let e = calls("X", lang, target);
        assert_eq!(e.kind, EdgeKind::Instantiates, "{target}");
        assert_eq!(e.metadata.unwrap()["refKind"], "calls");
    }
}

#[test]
fn extends_becomes_implements_when_a_non_interface_targets_an_interface() {
    let e = edge_of(
        EdgeKind::Extends.into(),
        "I",
        Language::Typescript,
        "src",
        "iface",
    );
    assert_eq!(e.kind, EdgeKind::Implements);
    assert_eq!(e.metadata.unwrap()["refKind"], "extends");
    assert_eq!(
        edge_of(
            EdgeKind::Extends.into(),
            "P",
            Language::Swift,
            "src",
            "proto"
        )
        .kind,
        EdgeKind::Implements
    );
    assert_eq!(
        edge_of(
            EdgeKind::Extends.into(),
            "C",
            Language::Typescript,
            "src",
            "class"
        )
        .kind,
        EdgeKind::Extends
    );
    assert_eq!(
        edge_of(
            EdgeKind::Extends.into(),
            "I",
            Language::Typescript,
            "srciface",
            "iface"
        )
        .kind,
        EdgeKind::Extends
    );
}

#[test]
fn a_go_call_to_a_type_is_a_reference() {
    assert_eq!(
        calls("Kind", Language::Go, "gotype").kind,
        EdgeKind::References
    );
}

#[test]
fn a_bare_pascal_call_to_a_type_is_a_typecast_reference_but_a_dotted_one_is_not() {
    assert_eq!(
        calls("TButton", Language::Pascal, "pasclass").kind,
        EdgeKind::References
    );
    assert_eq!(
        calls("TButton.Create", Language::Pascal, "pasclass").kind,
        EdgeKind::Instantiates
    );
}
