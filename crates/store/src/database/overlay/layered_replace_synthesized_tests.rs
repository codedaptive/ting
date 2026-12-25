// codechi:test zit
mod integration {
    use shared::EdgeKind;

    use crate::database::test_store::{edge, file, node, writer};
    use crate::{EdgeReads, FileWrites, LayeredStore, StoreBatch, SynthesisWrites};

    #[test]
    fn zit_replacing_synthesis_keeps_an_edge_below_on_its_target_s_pair() {
        let (dir, base) = writer("synthesis-absent-target");
        let value = edge("source", "old", EdgeKind::Calls, Some(1));
        base.write_batch(&StoreBatch {
            nodes: &[node("source", "source", "b.ts", 1), node("old", "target", "a.ts", 1)],
            files: &[file("a.ts", "old"), file("b.ts", "b")],
            edges: &[value.clone()], ..Default::default()
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::replace_file_rows(&layer, &["a.ts"], &StoreBatch {
            nodes: &[node("new", "target", "a.ts", 2)], files: &[file("a.ts", "new")], ..Default::default()
        }).unwrap();
        SynthesisWrites::replace_synthesized_edges(&layer, &[], &[]).unwrap();
        assert_eq!(layer.edges_of_kind(&[]).unwrap(), [edge("source", "new", EdgeKind::Calls, Some(1))]);
    }
}
