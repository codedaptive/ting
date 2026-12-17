//! Interface caps, deduplication and exclusions (4fdda779, callback-synthesizer.ts:1816-1880).

use crate::support::{node, synth_index::SynthIndex};
use ::resolve_interface::interface_override_edges;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind};
use ::graph_data::StoreBatch;

fn n(id: &str, kind: NodeKind, name: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        file_path: format!("{id}.swift"),
        language: Language::Swift,
        ..node(kind, name, id, "fixture.ts", line, false)
    }
}

fn e(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line: None,
        column: None,
        provenance: None,
    }
}

fn run(nodes: &[Node], edges: &[Edge]) -> Vec<Edge> {
    let index = SynthIndex::new(&[], false);
    index
        .store()
        .write_batch(&StoreBatch {
            nodes,
            edges,
            ..StoreBatch::default()
        })
        .unwrap();
    index.run(interface_override_edges)
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_forty_is_counted_across_base_methods_and_resets_for_each_supertype_and_concrete", || {
        let mut nodes = vec![
            n("a", NodeKind::Class, "A", 1),
            n("b", NodeKind::Class, "B", 1),
            n("c", NodeKind::Class, "C", 1),
            n("d", NodeKind::Struct, "D", 1),
        ];
        let mut edges = vec![
            e("c", "a", EdgeKind::Extends),
            e("c", "b", EdgeKind::Implements),
            e("d", "a", EdgeKind::Implements),
        ];
        for i in 0..41 {
            for owner in ["a", "b", "c", "d"] {
                let id = format!("{owner}{i:02}");
                nodes.push(n(&id, NodeKind::Method, &format!("m{i}"), i + 2));
                edges.push(e(owner, &id, EdgeKind::Contains));
            }
        }
        let result = run(&nodes, &edges);
        assert_eq!(result.len(), 120);
        for (source, target) in [("a", "c"), ("b", "c"), ("a", "d")] {
            assert_eq!(
                result
                    .iter()
                    .filter(|edge| edge.source.starts_with(source) && edge.target.starts_with(target))
                    .count(),
                40
            );
        }
    }),
    ("rit_duplicate_supertypes_and_shared_base_methods_emit_each_pair_once", || {
        let nodes = [
            n("a", NodeKind::Class, "A", 1),
            n("b", NodeKind::Class, "B", 1),
            n("c", NodeKind::Class, "C", 1),
            n("bm", NodeKind::Method, "f", 2),
            n("cm", NodeKind::Method, "f", 3),
        ];
        let result = run(
            &nodes,
            &[
                e("a", "bm", EdgeKind::Contains),
                e("b", "bm", EdgeKind::Contains),
                e("c", "cm", EdgeKind::Contains),
                e("c", "a", EdgeKind::Implements),
                e("c", "a", EdgeKind::Extends),
                e("c", "b", EdgeKind::Extends),
                e("c", "c", EdgeKind::Extends),
            ],
        );
        assert_eq!(result.len(), 1);
        assert_eq!((&*result[0].source, &*result[0].target), ("bm", "cm"));
    }),
    ("rit_only_allowed_base_languages_and_contained_allowed_methods_participate", || {
        for language in [
            Language::Swift,
            Language::Rust,
            Language::Java,
            Language::Kotlin,
            Language::Csharp,
            Language::Scala,
            Language::Go,
            Language::Arkts,
            Language::Typescript,
            Language::Javascript,
            Language::Tsx,
            Language::Jsx,
            Language::Python,
        ] {
            let mut nodes = [
                n("a", NodeKind::Class, "A", 1),
                n("b", NodeKind::Class, "B", 1),
                n("am", NodeKind::Method, "f", 2),
                n("bm", NodeKind::Method, "f", 2),
            ];
            nodes[0].language = language;
            nodes[3].language = language;
            let edges = [
                e("a", "am", EdgeKind::Contains),
                e("b", "bm", EdgeKind::Contains),
                e("b", "a", EdgeKind::Extends),
            ];
            assert_eq!(
                run(&nodes, &edges).len(),
                usize::from(language != Language::Python)
            );
            nodes[0].language = Language::Swift;
            assert_eq!(
                run(&nodes, &edges).len(),
                usize::from(language != Language::Python)
            );
            nodes[3].language = Language::Swift;
            nodes[3].kind = NodeKind::Function;
            assert!(run(&nodes, &edges).is_empty());
        }
    }),
    ("rit_an_impl_method_without_a_contains_edge_is_not_discovered", || {
        let nodes = [
            n("a", NodeKind::Interface, "A", 1),
            n("b", NodeKind::Struct, "B", 1),
            n("am", NodeKind::Method, "f", 2),
            n("bm", NodeKind::Method, "f", 2),
        ];
        assert!(run(
            &nodes,
            &[
                e("a", "am", EdgeKind::Contains),
                e("b", "a", EdgeKind::Implements)
            ]
        )
        .is_empty());
    }),
];
