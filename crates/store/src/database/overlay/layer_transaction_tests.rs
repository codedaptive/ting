mod integration {
    use super::super::read_hidden_totals::read_hidden_totals;
    use crate::database::test_store::{file, seeded};
    use crate::{FileWrites, LayeredStore, StoreBatch};

    #[test]
    fn layer_transaction_stamps_commits_and_clears_unpinned_or_stale_totals() {
        for stale in [false, true] {
            let (dir, base) = seeded("layer-transaction");
            let pin = base.content_revision().unwrap();
            let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
            let read = || read_hidden_totals(layer.overlay.rows().as_ref()).unwrap();
            for path in ["a.ts", "b.ts"] {
                layer.write_batch(&StoreBatch {
                    files: &[file(path, "changed")],
                    ..Default::default()
                }).unwrap();
                let (stored_pin, content, _) = read().unwrap();
                assert_eq!((stored_pin, content), (pin, layer.overlay.content_revision().unwrap()));
            }
            if stale {
                layer.write_batch_pinned(&StoreBatch::default(), pin + 1).unwrap();
            } else {
                layer.clear_overlay_removing(&[]).unwrap();
            }
            assert_eq!(read(), None);
            assert_eq!(layer.overlay.rows().count("hidden_totals", None).unwrap(), 0);
        }
    }
}
