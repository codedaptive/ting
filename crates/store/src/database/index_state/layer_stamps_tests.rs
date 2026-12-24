// codechi:test zit
//! `LayerStamps for Store`: one entry from the store's own rows; a write handle's stack, top first.

mod integration {
    use std::path::Path;

    use crate::database::overlay::layer_stamps::LayerStamps;
    use crate::database::test_store::writer;
    use crate::identity::{GraphIdentityFields, IdentityRecord};
    use crate::{IndexCompletion, LayerId, LayerOrigin, LayerState, LayeredStore, Store, StoreBatch};

    fn state(
        path: &Path,
        recorded: Option<&str>,
        writes: u64,
        completion: IndexCompletion,
        origin: Option<LayerOrigin>,
    ) -> LayerState {
        LayerState {
            layer: LayerId::new(path),
            recorded_revision: recorded.map(Into::into),
            writes,
            completion,
            origin,
        }
    }

    #[test]
    fn zit_layer_stamps() {
        let (dir, store) = writer("layer-stamps");
        let path = store.path().to_path_buf();
        assert_eq!(
            store.layer_stamps().unwrap(),
            [(0, state(&path, None, 0, IndexCompletion::Unrecorded, None), false)]
        );
        store.begin_index_job(1).unwrap();
        store.mark_copied_in(1).unwrap();
        assert_eq!(
            store.layer_stamps().unwrap(),
            [(0, state(&path, None, 0, IndexCompletion::Incomplete, None), true)]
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
            state(&path, Some("abc123"), 1, IndexCompletion::Complete, None)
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
                state(&overlay_path, None, 0, IndexCompletion::Unrecorded, None),
                finished[0].1.clone()
            ]
        );
        assert_eq!(stack[1].0, finished[0].0, "the base's revision");
    }

    #[test]
    fn zit_layer_stamps_origin() {
        let (dir, store) = writer("layer-stamps-origin");
        let path = store.path().to_path_buf();
        assert_eq!(store.layer_stamps().unwrap()[0].1.origin, None, "before the record");
        let fields = GraphIdentityFields {
            store_format: 15,
            extraction_version: 28,
            repository: "repo".into(),
            commit: "commit".into(),
            scope_digest: "scope".into(),
            parent: Some("parent".into()),
            outside_inputs_digest: "outside".into(),
        };
        store
            .finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1)
            .unwrap();
        let graph = Some(LayerOrigin::Graph {
            branch: None,
            identity: "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65".into(),
        });
        let reader = Store::open_reader(&path).unwrap();
        for (case, opened) in [("writer after its finish", &store), ("reader", &reader)] {
            assert_eq!(opened.layer_stamps().unwrap()[0].1.origin, graph, "{case}");
        }
        drop(reader);
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(store))
            .unwrap()
            .into_store();
        let origins: Vec<Option<LayerOrigin>> = handle
            .layer_stamps()
            .unwrap()
            .into_iter()
            .map(|(_, state, _)| state.origin)
            .collect();
        assert_eq!(origins, [None, graph], "overlay then base");
    }
}
