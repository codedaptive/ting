mod integration {
    use super::super::tombstone_path::tombstone_path;
    use crate::database::test_store::{file, writer};
    use crate::{IndexLayer, LayeredStore, StoreBatch};

    #[test]
    fn replacement_beats_visible_base_but_not_the_file_it_hides() {
        let (dir, base) = writer("latest-replaced");
        let mut old = file("a.ts", "old");
        old.indexed_at = 90;
        let mut visible = file("b.ts", "base");
        visible.indexed_at = 10;
        let mut deleted = file("d.ts", "deleted");
        deleted.indexed_at = 100;
        base.write_batch(&StoreBatch { files: &[old, visible, deleted], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_transaction(|rows| tombstone_path(rows, "d.ts")).unwrap();
        let mut new = file("a.ts", "new");
        new.indexed_at = 30;
        layer.overlay.write_batch(&StoreBatch { files: &[new], ..Default::default() }).unwrap();
        assert_eq!(layer.last_indexed_at().unwrap(), Some(30));
    }
}
