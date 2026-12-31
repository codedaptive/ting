// codechi:test zit
//! `LayerStamps for LayeredStore`: every layer of the stack, top first; a base that moved is a moved stamp.

mod integration {
    use super::super::layer_stamps::LayerStamps;
    use crate::database::test_store::{file, writer};
    use crate::{IndexCompletion, LayerId, LayeredStore, Store, StoreBatch};

    #[test]
    fn zit_layered_layer_stamps() {
        let (dir, base) = writer("layered-layer-stamps");
        base.finish_index_job(
            &StoreBatch::default(),
            &[("indexed_at_commit", "abc123")],
            1,
        )
        .unwrap();
        base.mark_copied_in(2).unwrap();
        let base_path = base.path().to_path_buf();
        let middle_path = dir.join("middle.db");
        let top_path = dir.join("top.db");
        let middle = LayeredStore::create(&middle_path, Box::new(base)).unwrap();
        middle.overlay.set_metadata("write_count", "4", 1).unwrap();
        let top = LayeredStore::create(&top_path, Box::new(middle)).unwrap();
        top.overlay.mark_copied_in(2).unwrap();
        let before = top.layer_stamps().unwrap();
        // (layer, recorded revision, writes, completion, copied-in), top first
        let expected = [
            (
                LayerId::new(&top_path),
                None,
                0,
                IndexCompletion::Unrecorded,
                true,
            ),
            (
                LayerId::new(&middle_path),
                None,
                4,
                IndexCompletion::Complete,
                false,
            ),
            (
                LayerId::new(&base_path),
                Some("abc123".to_string()),
                1,
                IndexCompletion::Complete,
                true,
            ),
        ];
        let got: Vec<_> = before
            .iter()
            .map(|(_, s, copied)| {
                (
                    s.layer.clone(),
                    s.recorded_revision.clone(),
                    s.writes,
                    s.completion,
                    *copied,
                )
            })
            .collect();
        assert_eq!(got, expected);
        let base_writer = Store::open_writer(&base_path).unwrap();
        base_writer
            .write_batch(&StoreBatch {
                files: &[file("moved.ts", "v1")],
                ..Default::default()
            })
            .unwrap();
        let after = top.layer_stamps().unwrap();
        assert_eq!(after[..2], before[..2], "the overlays did not move");
        assert_ne!(
            after[2].0, before[2].0,
            "the base's revision moved, with no stale-pin error"
        );
    }
}
