// codechi:test zit
mod integration {
    use std::sync::Arc;

    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::file;
    use crate::{Store, StoreBatch, StoreError};

    #[test]
    fn zit_a_stale_overlay_gathers_nothing() {
        let f = fixture("shadowed-reads-stale");
        let writer = Store::open_writer(f.layer.base.layer_id().path()).unwrap();
        writer.write_batch(&StoreBatch { files: &[file("moved.ts", "m")], ..Default::default() }).unwrap();
        assert!(matches!(f.layer.shadowed_reads(), Err(StoreError::StaleLayer { .. })));
    }

    #[test]
    fn zit_an_overlay_write_replaces_the_cached_set() {
        let f = fixture("shadowed-reads-cache");
        let first = f.layer.shadowed_reads().unwrap();
        assert!(Arc::ptr_eq(&first, &f.layer.shadowed_reads().unwrap()));
        f.layer.overlay.write_batch(&StoreBatch { files: &[file("b.ts", "rewritten")], ..Default::default() }).unwrap();
        let after = f.layer.shadowed_reads().unwrap();
        assert!(after.hides_path("b.ts"));
        assert!(after.hides_node("b1"));
        assert!(!first.hides_path("b.ts"));
    }
}
