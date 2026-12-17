// codechi:test zit
//! `LayerStamps for Store`: one entry from the store's own rows; a write handle's stack, top first.

mod integration {
    use std::path::Path;

    use crate::database::overlay::layer_stamps::LayerStamps;
    use crate::database::test_store::writer;
    use crate::{IndexCompletion, LayerId, LayerState, LayeredStore, Store, StoreBatch};

    fn state(
        path: &Path,
        recorded: Option<&str>,
        writes: u64,
        completion: IndexCompletion,
    ) -> LayerState {
        LayerState {
            layer: LayerId::new(path),
            recorded_revision: recorded.map(Into::into),
            writes,
            completion,
        }
    }

    #[test]
    fn zit_layer_stamps() {
        let (dir, store) = writer("layer-stamps");
        let path = store.path().to_path_buf();
        assert_eq!(
            store.layer_stamps().unwrap(),
            [(0, state(&path, None, 0, IndexCompletion::Unrecorded), false)]
        );
        store.begin_index_job(1).unwrap();
        store.mark_copied_in(1).unwrap();
        assert_eq!(
            store.layer_stamps().unwrap(),
            [(0, state(&path, None, 0, IndexCompletion::Incomplete), true)]
        );
        store
            .finish_index_job(
                &StoreBatch::default(),
                &[("indexed_at_commit", "abc123")],
                2,
            )
            .unwrap();
        let finished = store.layer_stamps().unwrap();
        assert_eq!(finished.len(), 1);
        assert!(!finished[0].2);
        assert_eq!(finished[0].0, store.revision().unwrap(), "the store's revision");
        assert_eq!(
            finished[0].1,
            state(&path, Some("abc123"), 1, IndexCompletion::Complete)
        );
        assert_eq!(
            Store::open_reader(&path).unwrap().layer_stamps().unwrap(),
            finished,
            "reader"
        );
        let overlay_path = dir.join("overlay.db");
        let handle = LayeredStore::create(&overlay_path, Box::new(store))
            .unwrap()
            .into_store();
        handle.mark_copied_in(3).unwrap();
        let stack = handle.layer_stamps().unwrap();
        assert!(stack[0].2);
        assert!(!stack[1].2);
        let states: Vec<LayerState> = stack.iter().map(|(_, state, _)| state.clone()).collect();
        assert_eq!(
            states,
            [
                state(&overlay_path, None, 0, IndexCompletion::Unrecorded),
                finished[0].1.clone()
            ]
        );
        assert_eq!(stack[1].0, finished[0].0, "the base's revision");
    }
}
