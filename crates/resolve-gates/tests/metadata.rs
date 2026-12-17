//! `create_edges`: kind promotions, fan-out and the metadata keys.

use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{AlsoTarget, ResolvedBy, ResolvedRef};
use ::shared_model::{Edge, EdgeKind, Language, NodeKind, ReferenceKind};
use resolve_gates::create_edges;
use serde_json::{Map, Value, json};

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
    let e = create_edges(&ctx, &[resolved])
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
    let edges = create_edges(&ctx, &[resolved]);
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
