// codechi:test zit
mod integration {
    use std::sync::Arc;

    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::file;
    use crate::{Store, StoreBatch, StoreError};

    #[test]
    fn zit_a_current_pin_answers_the_cached_set() {
        let f = fixture("write-shadow-current");
        assert!(Arc::ptr_eq(&f.layer.write_shadow().unwrap(), &f.layer.shadowed_reads().unwrap()));
    }

    #[test]
    fn zit_a_stale_pin_answers_a_fresh_set_the_reads_refuse() {
        let f = fixture("write-shadow-stale");
        let writer = Store::open_writer(f.layer.base.layer_id().path()).unwrap();
        writer.write_batch(&StoreBatch { files: &[file("moved.ts", "m")], ..Default::default() }).unwrap();
        assert!(matches!(f.layer.shadowed_reads(), Err(StoreError::StaleLayer { .. })));
        let shadow = f.layer.write_shadow().unwrap();
        assert!(shadow.hides_path("a.ts") && shadow.hides_path("d.ts"));
        assert!(shadow.hides_node("old-a") && shadow.hides_node("old-d"));
        assert!(!shadow.hides_path("moved.ts"));
    }
}
