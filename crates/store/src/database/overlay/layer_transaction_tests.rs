// codechi:test zit
mod integration {
    use super::super::read_hidden_totals::read_hidden_totals;
    use crate::database::test_store::{file, seeded};
    use crate::{FileWrites, LayeredStore, Store, StoreBatch};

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
                let (stamp, _) = read().unwrap();
                assert_eq!(stamp.chain, [pin]);
                assert_eq!(stamp.content, layer.overlay.content_revision().unwrap());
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

    #[test]
    fn layer_transaction_clears_a_stacked_stamp_when_the_middle_is_stale() {
        let (dir, base) = seeded("stacked-layer-transaction");
        let path = base.path().to_owned();
        let revision = base.content_revision().unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let pin = middle.overlay.content_revision().unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        let rows = top.overlay.rows();
        top.write_batch(&StoreBatch {
            files: &[file("top.ts", "new")],
            ..Default::default()
        }).unwrap();
        let (stamp, _) = read_hidden_totals(&*rows).unwrap().unwrap();
        assert_eq!(stamp.chain, [pin, revision]);
        assert_eq!(stamp.content, top.overlay.content_revision().unwrap());
        Store::open_writer(&path).unwrap().write_batch(&StoreBatch {
            files: &[file("base.ts", "new")],
            ..Default::default()
        }).unwrap();
        top.layer_transaction(|_| Ok(())).unwrap();
        assert_eq!(rows.count("hidden_totals", None).unwrap(), 0);
    }
}
