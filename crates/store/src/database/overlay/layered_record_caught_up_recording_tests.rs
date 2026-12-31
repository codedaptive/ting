// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::identity::{IdentityRecord, OwnGeneration, OwnGenerationInputs, RecordedIdentity};
    use crate::{LayerOrigin, LayeredStore, StateRead, Store};

    #[test]
    fn zit_layered_record_caught_up_recording() {
        let (dir, base) = writer("layered-record-caught-up-recording");
        base.set_metadata("head", "base", 3).unwrap();
        let base_path = base.path().to_path_buf();
        let folder = dir.join("folder");
        let index = folder.join(".ccting");
        std::fs::create_dir_all(&index).unwrap();
        let path = index.join("ccting-own-2.db");
        let generation = OwnGeneration { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into(), generation: 2 };
        let inputs = OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None };
        let record = IdentityRecord::Own { generation: generation.clone(), inputs: inputs.clone(), layers_below: vec![] };
        let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
        layer.record_caught_up_recording(&[("head", "new"), ("other", "value")], &record, 9).unwrap();
        let raw = rusqlite::Connection::open(&path).unwrap();
        let rows: Vec<(String, String, i64)> = raw.prepare(
            "SELECT key, value, updated_at FROM project_metadata WHERE key IN ('head','other') ORDER BY key",
        ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, vec![("head".into(), "new".into(), 9), ("other".into(), "value".into(), 9)], "overlay metadata");
        assert_eq!(layer.overlay.recorded_identity().unwrap(), Some(RecordedIdentity::Own { generation, inputs }), "overlay identity");
        let StateRead::Read { states, .. } = layer.read_one_state(|_| Ok(())).unwrap() else { panic!("own: unsettled") };
        assert_eq!(states[0].origin, Some(LayerOrigin::Own { generation: 2 }), "own: refreshed origin");
        let base = Store::open_reader(&base_path).unwrap();
        assert_eq!(base.metadata("head").unwrap().as_deref(), Some("base"), "base metadata");
        assert_eq!(base.metadata("other").unwrap(), None, "base metadata");
        assert_eq!(base.recorded_identity().unwrap(), None, "base identity");
    }
}
