// codechi:test zit
//! The fork plan/window tests at the store boundary: one edges-first scan, tie by path, no top-N window.

mod integration {
    use super::super::add_file::add_file;
    use super::super::record_reads::record_reads;
    use ::shared::EdgeKind;
    use crate::database::test_store::edge;
    use crate::database::test_store::node;
    use crate::database::test_store::writer;
    use crate::DominantFileResult;
    use crate::StoreBatch;

    #[test]
    fn zit_dominant_one_edges_first_scan_not_a_node_pair_probe_and_ties_break_by_path() {
        let (_dir, store) = writer("dominant-plan");
        add_file(&store, "src/zeta.ts", 25, false);
        add_file(&store, "src/alpha.ts", 25, false);
        let reads = record_reads(&store);
        assert_eq!(
            store.dominant_file().unwrap(),
            Some(DominantFileResult {
                file_path: "src/alpha.ts".into(),
                edge_count: 25,
                next_edge_count: 25
            })
        );
        let graph: Vec<_> = reads
            .lock()
            .unwrap()
            .iter()
            .filter(|(t, _)| t == "nodes" || t == "edges")
            .cloned()
            .collect();
        assert_eq!(
            graph,
            [
                ("edges".into(), vec!["source".into(), "target".into()]),
                ("nodes".into(), vec!["id".into(), "file_path".into()])
            ]
        );
    }

    #[test]
    fn zit_dominant_twenty_tests_do_not_hide_the_app_and_nineteen_do_not_hide_its_runner_up() {
        for tests in [19, 20] {
            let (_dir, store) = writer("dominant-window");
            add_file(&store, "src/core.ts", 60, false);
            add_file(&store, "src/second.ts", 50, false);
            for i in 0..tests {
                add_file(&store, &format!("tests/t{i}.test.ts"), 70, false);
            }
            assert_eq!(
                store.dominant_file().unwrap(),
                Some(DominantFileResult {
                    file_path: "src/core.ts".into(),
                    edge_count: 60,
                    next_edge_count: 50
                })
            );
        }
    }

    #[test]
    fn zit_dominant_generated_headers_beyond_the_first_batch_are_filtered() {
        let (_dir, store) = writer("dominant-generated-window");
        add_file(&store, "src/core.ts", 60, false);
        add_file(&store, "src/second.ts", 50, false);
        for i in 0..25 {
            add_file(&store, &format!("src/models/model{i}.ts"), 70, true);
        }
        let reads = record_reads(&store);
        assert_eq!(
            store.dominant_file().unwrap(),
            Some(DominantFileResult {
                file_path: "src/core.ts".into(),
                edge_count: 60,
                next_edge_count: 50
            })
        );
        // Two ranked batches are checked before two useful candidates survive.
        assert_eq!(
            reads
                .lock()
                .unwrap()
                .iter()
                .filter(|(t, c)| t == "files" && c == &["path"])
                .count(),
            2
        );
    }

    #[test]
    fn zit_dominant_filters_the_wide_test_reading_singular_test_and_generated_paths() {
        let (_dir, store) = writer("dominant-filter");
        for path in [
            "examples/example.ts",
            "samples/sample.ts",
            "fixtures/fixture.ts",
            "benchmarks/bench.ts",
            "demos/demo.ts",
            "src/__TeSt__/case.ts",
            "api/rpc.pb.go",
            "src/payroll.ts",
        ] {
            add_file(&store, path, 80, path == "src/payroll.ts");
        }
        add_file(&store, "src/core.ts", 20, false);
        assert_eq!(
            store.dominant_file().unwrap(),
            Some(DominantFileResult {
                file_path: "src/core.ts".into(),
                edge_count: 20,
                next_edge_count: 0
            })
        );
    }

    #[test]
    fn zit_dominant_floor_counts_only_in_file_edges_with_both_endpoints_and_keeps_all_kinds() {
        let (_dir, store) = writer("dominant-floor");
        add_file(&store, "core.ts", 19, false);
        add_file(&store, "other.ts", 1, false);
        let nodes = [node("isolated", "isolated", "isolated.ts", 1)];
        let edges = [
            edge("core.ts:s", "other.ts:t", EdgeKind::Calls, Some(90)),
            edge("core.ts:s", "missing", EdgeKind::Calls, Some(91)),
            edge("missing", "core.ts:s", EdgeKind::Calls, Some(92)),
        ];
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(store.dominant_file().unwrap(), None);
        let edges = [edge("core.ts:s", "core.ts:s", EdgeKind::Contains, Some(93))];
        store
            .write_batch(&StoreBatch {
                edges: &edges,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(
            store.dominant_file().unwrap(),
            Some(DominantFileResult {
                file_path: "core.ts".into(),
                edge_count: 20,
                next_edge_count: 1
            })
        );
    }
}
