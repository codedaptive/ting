// codechi:test zit
mod integration {
    use super::super::latest_indexed_outside::LatestIndexedOutside;
    use crate::database::test_store::{file, writer};
    use crate::StoreBatch;

    #[test]
    fn zit_latest_visible_timestamp() {
        let (_dir, store) = writer("latest-visible");
        assert_eq!(store.latest_indexed_at_outside(&|_| false).unwrap(), None);
        let files = [("a", 10), ("b", 20), ("c", 30)].map(|(path, time)| {
            let mut record = file(path, "hash");
            record.indexed_at = time;
            record
        });
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        for (hidden, expected) in [("", Some(30)), ("c", Some(20)), ("abc", None)] {
            assert_eq!(store.latest_indexed_at_outside(&|p| hidden.contains(p)).unwrap(), expected, "{hidden}");
        }
    }

    #[test]
    fn zit_skips_a_full_page_and_one_more_hidden_file() {
        let (_dir, store) = writer("latest-paged");
        let files: Vec<_> = (1..=258).map(|time| {
            let mut record = file(&time.to_string(), "hash");
            record.indexed_at = time;
            record
        }).collect();
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        assert_eq!(store.latest_indexed_at_outside(&|p| p != "1").unwrap(), Some(1));
    }
}
