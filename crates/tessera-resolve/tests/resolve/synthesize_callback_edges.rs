//! Gating, merge order and mock filtering (fork 4fdda779, callback-synthesizer.ts:5471-5707).

use ::resolve_synthesis::synthesize_callback_edges;
use ::resolve_synthesis_graph::{StoreSynthesisGraph, SynthPass};
use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::shared_model::{Edge, EdgeKind, FileRecord, Language, NodeKind, Provenance};
use ::store::StoreBatch;

fn edge(source: &str, target: &str, tag: &str) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: Some(serde_json::Map::from_iter([(
            "synthesizedBy".into(),
            tag.into(),
        )])),
        line: None,
        column: None,
        provenance: Some(Provenance::Heuristic),
    }
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_only_passes_enabled_by_the_indexed_file_languages_run", || {
        let temp = crate::support::temp_store("synthesis-gates");
        temp.store
            .write_batch(&StoreBatch {
                files: &[FileRecord {
                    path: "a.swift".into(),
                    content_hash: "hash".into(),
                    language: Language::Swift,
                    size: 0,
                    modified_at: 0,
                    indexed_at: 0,
                    node_count: 0,
                    errors: None,
                    generated: None,
                }],
                ..StoreBatch::default()
            })
            .unwrap();
        let passes = [
            SynthPass {
                name: "absent",
                gate: |languages| languages.contains(&Language::Kotlin),
                run: |_, _| panic!("a gated-out pass must not run"),
            },
            SynthPass {
                name: "present",
                gate: |languages| languages.contains(&Language::Swift),
                run: |_, _| vec![edge("a", "b", "swift")],
            },
        ];
        assert_eq!(
            synthesize_callback_edges(
                &StoreSynthesisGraph::new(&temp.store),
                &MemoryContext::default(),
                &passes
            ),
            vec![edge("a", "b", "swift")]
        );
    }),
    ("rit_the_first_edge_wins_within_and_between_passes_regardless_of_kind_or_line", || {
        let temp = crate::support::temp_store("synthesis-merge");
        let mut passes = [
            SynthPass {
                name: "first",
                gate: |_| true,
                run: |_, _| {
                    vec![
                        edge("a", "b", "first"),
                        Edge {
                            line: Some(7),
                            ..edge("a", "b", "duplicate")
                        },
                    ]
                },
            },
            SynthPass {
                name: "second",
                gate: |_| true,
                run: |_, _| {
                    vec![
                        Edge {
                            kind: EdgeKind::References,
                            ..edge("a", "b", "second")
                        },
                        edge("b", "a", "reverse"),
                    ]
                },
            },
        ];
        assert_eq!(
            synthesize_callback_edges(
                &StoreSynthesisGraph::new(&temp.store),
                &MemoryContext::default(),
                &passes
            ),
            vec![edge("a", "b", "first"), edge("b", "a", "reverse")]
        );
        passes.reverse();
        assert_eq!(
            synthesize_callback_edges(
                &StoreSynthesisGraph::new(&temp.store),
                &MemoryContext::default(),
                &passes
            ),
            vec![
                Edge {
                    kind: EdgeKind::References,
                    ..edge("a", "b", "second")
                },
                edge("b", "a", "reverse")
            ]
        );
    }),
    ("rit_the_deduplication_key_is_the_forks_literal_endpoint_join", || {
        let temp = crate::support::temp_store("synthesis-joined-key");
        let passes = [SynthPass {
            name: "joined",
            gate: |_| true,
            run: |_, _| vec![edge("a>b", "c", "first"), edge("a", "b>c", "second")],
        }];
        assert_eq!(
            synthesize_callback_edges(
                &StoreSynthesisGraph::new(&temp.store),
                &MemoryContext::default(),
                &passes
            ),
            vec![edge("a>b", "c", "first")]
        );
    }),
    ("rit_mock_targets_accept_test_sources_and_missing_sources_but_not_production", || {
        let temp = crate::support::temp_store("synthesis-mocks");
        let mut ctx = MemoryContext::default();
        ctx.add_file("__mocks__/api.swift", "");
        ctx.add_node(node(
            "mock",
            NodeKind::Variable,
            "mock",
            "mock",
            "__mocks__/api.swift",
            Language::Swift,
            1,
        ));
        ctx.add_node(node(
            "prod",
            NodeKind::Function,
            "prod",
            "prod",
            "src/app.swift",
            Language::Swift,
            1,
        ));
        ctx.add_node(node(
            "test",
            NodeKind::Function,
            "test",
            "test",
            "tests/app.swift",
            Language::Swift,
            1,
        ));
        let passes = [SynthPass {
            name: "mocks",
            gate: |_| true,
            run: |_, _| {
                vec![
                    edge("prod", "mock", "hidden"),
                    edge("test", "mock", "test"),
                    edge("missing", "mock", "missing"),
                    edge("prod", "real", "normal"),
                ]
            },
        }];
        assert_eq!(
            synthesize_callback_edges(&StoreSynthesisGraph::new(&temp.store), &ctx, &passes),
            vec![
                edge("test", "mock", "test"),
                edge("missing", "mock", "missing"),
                edge("prod", "real", "normal")
            ]
        );
    }),
    ("rit_no_passes_produce_no_edges", || {
        let temp = crate::support::temp_store("synthesis-no-passes");
        assert!(synthesize_callback_edges(
            &StoreSynthesisGraph::new(&temp.store),
            &MemoryContext::default(),
            &[]
        )
        .is_empty());
    }),
];
