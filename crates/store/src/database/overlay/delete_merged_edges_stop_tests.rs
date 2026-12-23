// codechi:test zit
mod integration {
    use std::sync::atomic::AtomicBool;
    use shared::EdgeKind;

    use super::super::delete_merged_edges::delete_merged_edges;
    use super::super::delete_merged_edges_tests::integration::overrides;
    use crate::database::test_store::{edge, writer};
    use crate::{EdgeKey, LayeredStore, StoreBatch};

    #[test]
    fn zit_stop_after_first_key_reports_partial_deletion() {
        let (dir, base) = writer("delete-merged-stop");
        let edges = [edge("a", "b", EdgeKind::Calls, Some(1)), edge("a", "c", EdgeKind::Calls, Some(2))];
        base.write_batch(&StoreBatch { edges: &edges, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let keys: Vec<_> = edges.iter().map(EdgeKey::from).collect();
        let shadow = layer.write_shadow().unwrap();
        let stop = AtomicBool::new(true);
        let result = layer.overlay.write_transaction(|rows| delete_merged_edges(rows, &*layer.base, &shadow, &keys, Some(&stop))).unwrap();
        assert_eq!((result.value, result.stopped), (1, true));
        assert_eq!(overrides(&layer), 1);
    }
}
