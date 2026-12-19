// codechi:test rit
//! Swift extension merge order and per-run memo scope (4fdda779, callback-synthesizer.ts:1744-1776).

use super::interface_base_methods::interface_base_methods;
use super::interface_fixture_tests::{e, n};
use crate::synthesis::StoreSynthesisGraph;
use ::resolve_base::test_support::TempStore;
use ::shared::{EdgeKind, Language, NodeKind};
use ::store::StoreBatch;

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn rit_swift_protocol_merges_own_methods_then_every_swift_class_namesake_once_per_run() {
    let temp = TempStore::new("interface-base-memo");
    let base = n("p", NodeKind::Interface, "P", 1);
    let extension = n("a", NodeKind::Class, "P", 1);
    let mut excluded = n("c", NodeKind::Class, "P", 1);
    excluded.language = Language::Python;
    let nodes = [
        base.clone(),
        extension.clone(),
        n("b", NodeKind::Class, "P", 1),
        excluded,
        n("d", NodeKind::Struct, "P", 1),
        n("m0", NodeKind::Method, "f", 2),
        n("m1", NodeKind::Method, "f", 3),
        n("m2", NodeKind::Method, "f", 4),
        n("bad", NodeKind::Method, "f", 5),
        n("fn", NodeKind::Function, "f", 6),
    ];
    let edges = [
        e("p", "m0", EdgeKind::Contains),
        e("a", "m1", EdgeKind::Contains),
        e("b", "m2", EdgeKind::Contains),
        e("c", "bad", EdgeKind::Contains),
        e("d", "bad", EdgeKind::Contains),
        e("a", "fn", EdgeKind::Contains),
    ];
    temp.store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            edges: &edges,
            ..StoreBatch::default()
        })
        .unwrap();
    let graph = StoreSynthesisGraph::new(&temp.store);
    let mut methods_of = interface_base_methods(&graph);
    let ids = |methods: Vec<::shared::Node>| {
        methods
            .into_iter()
            .map(|method| method.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(methods_of(&base)), ["m0", "m1", "m2"]);
    assert_eq!(ids(methods_of(&extension)), ["m1"]);
    let extra = n("m3", NodeKind::Method, "g", 7);
    temp.store
        .write_batch(&StoreBatch {
            nodes: std::slice::from_ref(&extra),
            edges: &[e("a", "m3", EdgeKind::Contains)],
            ..StoreBatch::default()
        })
        .unwrap();
    assert_eq!(ids(methods_of(&base)), ["m0", "m1", "m2"]);
    assert_eq!(ids(methods_of(&extension)), ["m1"]);
    assert_eq!(
        ids(interface_base_methods(&graph)(&base)),
        ["m0", "m1", "m3", "m2"]
    );
    assert!(graph.take_error().is_none());
}

#[test]
#[ignore = "wider than a unit test: opens a real store on disk"]
fn rit_only_swift_interfaces_merge_namesake_classes() {
    for (language, kind) in [
        (Language::Rust, NodeKind::Interface),
        (Language::Swift, NodeKind::Class),
    ] {
        let temp = TempStore::new("interface-base-own");
        let mut base = n("p", kind, "P", 1);
        base.language = language;
        let method = n("m", NodeKind::Method, "f", 2);
        temp.store
            .write_batch(&StoreBatch {
                nodes: &[base.clone(), n("ext", NodeKind::Class, "P", 1), method],
                edges: &[e("ext", "m", EdgeKind::Contains)],
                ..StoreBatch::default()
            })
            .unwrap();
        assert!(interface_base_methods(&StoreSynthesisGraph::new(&temp.store))(&base).is_empty());
    }
}
