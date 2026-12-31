// codechi:test rit
mod integration {
    use shared::{Edge, EdgeKind};

    use crate::database::test_store::{edge, file, node, writer};
    use crate::test_dir::TestDir;
    use crate::{EdgeReads, FileWrites, LayeredStore, StoreBatch, SynthesisReplaceReport, SynthesisWrites};

    fn synthesized(source: &str, target: &str, line: u32) -> Edge {
        let mut value = edge(source, target, EdgeKind::Calls, Some(line));
        value.metadata = serde_json::json!({"synthesizedBy": "test"}).as_object().cloned();
        value
    }

    /// A base with `a` (a.ts) and `b` (b.ts), a plain edge `a -> b` (line 1) and a synthesized `b -> a` (line 2).
    fn layer(label: &str) -> (TestDir, LayeredStore) {
        let (dir, base) = writer(label);
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)];
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1)), synthesized("b", "a", 2)];
        let files = [file("a.ts", "a"), file("b.ts", "b")];
        base.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        (dir, layer)
    }

    fn inputs(layer: &LayeredStore) -> usize {
        layer.overlay.rows().query_projected("synthesis_inputs", &["file_path"], None, &[], None, None).unwrap().len()
    }

    #[test]
    fn zit_base_synthesized_edges_are_hidden_and_a_plain_base_edge_is_a_duplicate() {
        let (_dir, layer) = layer("synthesis-writes-base");
        let new = [edge("a", "b", EdgeKind::Calls, Some(1)), synthesized("a", "b", 7)];
        let report = SynthesisWrites::replace_synthesized_edges(&layer, &new, &["a.ts", "missing.ts", "a.ts"]).unwrap();
        let expected = SynthesisReplaceReport { removed_edges: 1, inserted_edges: 1, duplicate_edges: 1, inputs: 1 };
        assert_eq!(report, expected);
        let mut lines: Vec<_> = layer.edges_of_kind(&[]).unwrap().iter().map(|e| (e.source.clone(), e.line)).collect();
        lines.sort();
        assert_eq!(lines, [("a".to_string(), Some(1)), ("a".to_string(), Some(7))]);
        // a.ts is the base's file: the overlay's foreign key cannot name it.
        assert_eq!(inputs(&layer), 0);
    }

    #[test]
    fn zit_the_overlays_own_set_is_replaced_and_its_files_recorded() {
        let (_dir, layer) = layer("synthesis-writes-own");
        SynthesisWrites::replace_synthesized_edges(&layer, &[synthesized("a", "b", 7)], &[]).unwrap();
        let files = [file("c.ts", "c")];
        FileWrites::write_batch(&layer, &StoreBatch { files: &files, ..Default::default() }).unwrap();
        let report = SynthesisWrites::replace_synthesized_edges(&layer, &[], &["c.ts"]).unwrap();
        let expected = SynthesisReplaceReport { removed_edges: 1, inserted_edges: 0, duplicate_edges: 0, inputs: 1 };
        assert_eq!(report, expected);
        assert_eq!(layer.edges_of_kind(&[]).unwrap(), [edge("a", "b", EdgeKind::Calls, Some(1))]);
        assert_eq!(inputs(&layer), 1);
    }
}
