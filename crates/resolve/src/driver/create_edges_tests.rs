// codechi:test rit
//! `create_edges`: kind promotions, fan-out and the metadata keys.

use serde_json::{json, Map, Value};

use super::ReferenceResolver;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::AlsoTarget;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn kinds() -> ::resolve_base::context::MemoryContext {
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
    ReferenceResolver::new(&ctx)
        .create_edges(&[resolved])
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

#[test]
fn a_function_ref_is_a_references_edge_marked_fn_ref() {
    let e = edge_of(
        ReferenceKind::FunctionRef,
        "fn",
        Language::Typescript,
        "src",
        "fn",
    );
    assert_eq!(e.kind, EdgeKind::References);
    let meta = e.metadata.unwrap();
    assert_eq!(
        (meta["refKind"].as_str(), meta["fnRef"].as_bool()),
        (Some("function_ref"), Some(true))
    );
}

#[test]
fn the_strategys_edge_kind_overrides_the_references_own_and_keeps_it_in_ref_kind() {
    let r = uref(
        "src",
        "/x",
        EdgeKind::Calls.into(),
        "f",
        Language::Typescript,
        1,
    );
    let mut resolved = ResolvedRef::new(&r, "fn", 0.8, ResolvedBy::Framework);
    resolved.edge_kind = Some(EdgeKind::Navigates);
    let ctx = kinds();
    let e = ReferenceResolver::new(&ctx)
        .create_edges(&[resolved])
        .remove(0);
    assert_eq!(e.kind, EdgeKind::Navigates);
    assert_eq!(e.metadata.unwrap()["refKind"], "calls");
}

#[test]
fn also_targets_fan_out_with_their_own_metadata() {
    let r = uref(
        "src",
        "/go",
        EdgeKind::Calls.into(),
        "f",
        Language::Typescript,
        1,
    );
    let meta = |href: &str| -> Map<String, Value> {
        [("href".to_string(), json!(href))].into_iter().collect()
    };
    let mut resolved = ResolvedRef::new(&r, "fn", 0.8, ResolvedBy::Framework);
    resolved.metadata = Some(meta("/a"));
    resolved.also_targets = vec![AlsoTarget {
        target_node_id: "iface".into(),
        metadata: Some(meta("/b")),
    }];
    let ctx = kinds();
    let edges = ReferenceResolver::new(&ctx).create_edges(&[resolved]);
    assert_eq!(edges.len(), 2);
    assert_eq!(
        (
            edges[0].target.as_str(),
            edges[0].metadata.as_ref().unwrap()["href"].as_str()
        ),
        ("fn", Some("/a"))
    );
    assert_eq!(
        (
            edges[1].target.as_str(),
            edges[1].metadata.as_ref().unwrap()["href"].as_str()
        ),
        ("iface", Some("/b"))
    );
    assert_eq!(
        edges[1].metadata.as_ref().unwrap()["confidence"],
        json!(0.8)
    );
}
