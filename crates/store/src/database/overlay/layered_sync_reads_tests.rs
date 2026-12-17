// codechi:test rit
mod integration {
    use serde_json::json;
    use shared::{Edge, EdgeKind};

    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{edge, file, node, writer};
    use crate::test_dir::TestDir;
    use crate::{LayeredStore, Store, StoreBatch};

    /// The first id the overlay of a stack over a full index hands out is `1 << 40` plus its row id.
    const OVERLAY: i64 = 1 << 40;

    /// A base filled by `base_rows`, an overlay over it filled by `overlay_rows`, as the overlay write handle.
    fn handle(label: &str, base_rows: impl FnOnce(&Store), overlay_rows: impl FnOnce(&Store)) -> (TestDir, Store) {
        let (dir, base) = writer(label);
        base_rows(&base);
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        overlay_rows(&layer.overlay);
        (dir, layer.into_store())
    }

    fn synthesized(source: &str) -> Edge {
        let mut made = edge(source, source, EdgeKind::References, Some(9));
        made.metadata = Some(json!({"synthesizedBy": "test"}).as_object().unwrap().clone());
        made
    }

    #[test]
    fn zit_distinct_node_names_drop_names_only_hidden_rows_carry() {
        let (_dir, store) = handle(
            "sync-reads-names",
            |base| {
                let nodes = [
                    node("x1", "gone", "a.ts", 1),
                    node("x2", "shared", "a.ts", 5),
                    node("x3", "shared", "b.ts", 1),
                    node("x4", "kept", "b.ts", 5),
                ];
                let files = [file("a.ts", "old"), file("b.ts", "base")];
                base.write_batch(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
            },
            |overlay| {
                let nodes = [node("y1", "fresh", "a.ts", 1)];
                overlay.write_batch(&StoreBatch { nodes: &nodes, files: &[file("a.ts", "new")], ..Default::default() }).unwrap();
            },
        );
        assert_eq!(store.distinct_node_names().unwrap(), ["fresh", "kept", "shared"]);
    }

    #[test]
    fn zit_pending_references_in_files_merge_in_layered_id_order() {
        let f = fixture("sync-reads-pending-files");
        let store = f.layer.into_store();
        let cases: [(&[&str], i64, usize, Vec<(&str, i64)>); 5] = [
            (&["b.ts"], 0, 10, vec![("replace", 2), ("keep", 3)]),
            (&["a.ts"], 0, 10, vec![("new", OVERLAY + 2)]),
            (&["a.ts", "b.ts"], 2, 10, vec![("keep", 3), ("new", OVERLAY + 2)]),
            (&["a.ts", "b.ts"], 0, 1, vec![("replace", 2)]),
            (&[], 0, 10, vec![]),
        ];
        for (files, after, limit, expected) in cases {
            let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
            let found: Vec<(String, i64)> = store
                .pending_references_in_files_after(&files, after, limit, None)
                .unwrap()
                .into_iter()
                .map(|r| (r.reference_name, r.row_id.unwrap()))
                .collect();
            let expected: Vec<(String, i64)> = expected.into_iter().map(|(n, id)| (n.to_string(), id)).collect();
            assert_eq!(found, expected, "{files:?} after {after} limit {limit}");
        }
    }

    #[test]
    fn zit_synthesis_checks_answer_overlay_or_visible_base() {
        let (_dir, store) = handle(
            "sync-reads-synthesis",
            |base| {
                let nodes = [node("b1", "b", "b.ts", 1), node("c1", "c", "c.ts", 1), node("d1", "d", "d.ts", 1)];
                let files = [file("b.ts", "hb"), file("c.ts", "hc"), file("d.ts", "hd")];
                base.write_batch(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
                base.replace_synthesized_edges(&[synthesized("b1"), synthesized("d1")], &["b.ts", "d.ts"]).unwrap();
            },
            |overlay| {
                let nodes = [node("n1", "n", "n.ts", 1), node("d2", "d", "d.ts", 1)];
                let files = [file("n.ts", "hn"), file("d.ts", "hd-new")];
                overlay.write_batch(&StoreBatch { nodes: &nodes, files: &files, ..Default::default() }).unwrap();
                overlay.replace_synthesized_edges(&[synthesized("n1")], &["n.ts"]).unwrap();
            },
        );
        // d.ts: the base answers true, but the overlay replaced the file's content, so the base's rows there no
        // longer count.
        for (path, expected) in [("b.ts", true), ("n.ts", true), ("c.ts", false), ("d.ts", false)] {
            assert_eq!(store.has_synthesized_edges_touching_file(path).unwrap(), expected, "touching {path}");
            assert_eq!(store.was_synthesis_input(path).unwrap(), expected, "input {path}");
        }
    }
}
