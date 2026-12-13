use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    // callback-synthesizer.ts:5541-5542 (`langs`, `has`) and 5602-5605: a pass whose gate is false is never run.
    ("rit_a_pass_gated_on_an_absent_language_is_skipped", || {
        let index = project();
        let passes = [
            SynthPass {
                name: "kotlinOnly",
                gate: |langs| langs.contains(&Language::Kotlin),
                run: |_, _| panic!("a gated-out pass never runs"),
            },
            SynthPass {
                name: "swiftOnly",
                gate: |langs| langs.contains(&Language::Swift),
                run: |g, _| vec![tagged(&id_of(g, "prod"), &id_of(g, "helper"), "swift")],
            },
        ];
        assert_eq!(
            run(&index, &passes),
            vec![row("src/App.swift:1", "src/App.swift:2", "swift")]
        );
    }),
    // callback-synthesizer.ts:5699-5707: passEdges.flat() in REGISTRY order, keyed `source>target`, the first edge wins.
    ("rit_the_first_edge_per_source_and_target_in_registry_order_wins", || {
        let index = project();
        let a = SynthPass {
            name: "a",
            gate: |_| true,
            run: |g, _| first_pass(g),
        };
        let b = SynthPass {
            name: "b",
            gate: |_| true,
            run: |g, _| second_pass(g),
        };
        let (a2, b2) = (
            SynthPass {
                name: a.name,
                gate: a.gate,
                run: a.run,
            },
            SynthPass {
                name: b.name,
                gate: b.gate,
                run: b.run,
            },
        );
        assert_eq!(
            run(&index, &[a, b]),
            vec![
                row("src/App.swift:1", "src/App.swift:2", "a"),
                row("src/App.swift:2", "src/App.swift:1", "b"),
            ]
        );
        assert_eq!(
            run(&index, &[b2, a2]),
            vec![
                row("src/App.swift:1", "src/App.swift:2", "b"),
                row("src/App.swift:2", "src/App.swift:1", "b"),
            ]
        );
    }),
    // callback-synthesizer.ts:5692-5707 and 5463-5470 (`manualMockNodeIds`): an edge into a node of a `__mocks__/` file is
    // dropped unless its source is test code, which a missing source counts as (`!source || isTestPath(...)`).
    ("rit_an_edge_into_a_manual_mock_is_kept_only_from_test_code", || {
        let index = project();
        let passes = [SynthPass {
            name: "mocks",
            gate: |_| true,
            run: |g, _| {
                let api = id_of(g, "api");
                vec![
                    tagged(&id_of(g, "prod"), &api, "m"),
                    tagged(&id_of(g, "testIt"), &api, "m"),
                    tagged("no-such-node", &api, "m"),
                    tagged(&id_of(g, "prod"), &id_of(g, "helper"), "m"),
                ]
            },
        }];
        assert_eq!(
            run(&index, &passes),
            vec![
                row("tests/AppTests.swift:1", "__mocks__/Api.swift:1", "m"),
                row("?no-such-node", "__mocks__/Api.swift:1", "m"),
                row("src/App.swift:1", "src/App.swift:2", "m"),
            ]
        );
    }),
    // callback-synthesizer.ts:5712-5719: chunks of 2000 through insertEdges, and the count is `merged.length`, not what
    // was inserted; the store keeps one row per (source, target, kind, line, column).
    ("rit_writing_returns_the_edge_count_and_stores_a_duplicate_once", || {
        let index = project();
        let graph = index.graph();
        let edge = tagged(&id_of(&graph, "prod"), &id_of(&graph, "helper"), "w");
        let written = write_synthesized_edges(index.store(), &[edge.clone(), edge.clone()], &[])
            .expect("write the edges");
        assert_eq!(written, 2);
        assert_eq!(index.synthesized(), vec![edge]);
    }),
    ("rit_writing_more_than_one_chunk_stores_every_edge", || {
        let index = project();
        let graph = index.graph();
        let (prod, helper) = (id_of(&graph, "prod"), id_of(&graph, "helper"));
        let edges: Vec<Edge> = (1..=2001)
            .map(|line| Edge {
                line: Some(line),
                ..tagged(&prod, &helper, "w")
            })
            .collect();
        let written = write_synthesized_edges(index.store(), &edges, &[]).expect("write the edges");
        assert_eq!(written, 2001);
        assert_eq!(index.synthesized().len(), 2001);
    }),
];
