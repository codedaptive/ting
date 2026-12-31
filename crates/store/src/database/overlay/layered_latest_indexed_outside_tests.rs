// codechi:test zit
mod integration {
    use super::super::tombstone_path::tombstone_path;
    use crate::database::test_store::{file, writer};
    use crate::database::IndexLayer;
    use crate::{FileReads, LayeredStore, Store, StoreBatch};

    fn write(store: &Store, timestamps: &[(&str, i64)]) {
        let files: Vec<_> = timestamps.iter().map(|(path, time)| {
            let mut record = file(path, "hash");
            record.indexed_at = *time;
            record
        }).collect();
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
    }

    fn check(layer: &LayeredStore, expected: Option<i64>) {
        let latest = layer.last_indexed_at().unwrap();
        assert_eq!(latest, expected);
        assert_eq!(latest, layer.all_files().unwrap().iter().map(|f| f.indexed_at).max());
    }

    #[test]
    fn zit_latest_visible_across_overlay_and_base() {
        for (label, time, expected) in [
            ("older", Some(10), Some(20)),
            ("deleted", None, Some(20)),
            ("newer", Some(40), Some(40)),
        ] {
            let (dir, base) = writer(label);
            write(&base, &[("a", 30), ("b", 20)]);
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            if let Some(time) = time {
                write(&layer.overlay, &[("a", time)]);
            } else {
                layer.overlay.write_transaction(|rows| tombstone_path(rows, "a")).unwrap();
            }
            check(&layer, expected);
        }
    }

    #[test]
    fn zit_top_hides_middle_and_base_through_store_handle() {
        let (dir, base) = writer("latest-three-deep");
        write(&base, &[("a", 90), ("b", 80), ("c", 30)]);
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        write(&middle.overlay, &[("a", 10), ("d", 70)]);
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle.into_store())).unwrap();
        write(&top.overlay, &[("b", 20), ("d", 15)]);
        check(&top, Some(30));
    }
}
