// codechi:test zit
mod integration {
    use crate::database::test_store::writer;
    use crate::identity::{GraphIdentityFields, IdentityRecord, RecordedIdentity};
    use crate::{IndexCompletion, LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_record_caught_up_recording() {
        for case in ["writer", "into_store", "reader", "sealed", "other identity"] {
            let (dir, base) = writer(case);
            let fields = GraphIdentityFields {
                store_format: crate::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(),
                commit: "commit".into(), scope_digest: "scope".into(),
                parent: Some("parent".into()), outside_inputs_digest: "outside".into(),
            };
            let record = IdentityRecord::Graph(fields.clone());
            if case == "into_store" {
                base.set_metadata("head", "base", 3).unwrap();
            }
            let base_identity = base.recorded_identity().unwrap();
            let base_path = base.path().to_path_buf();
            let store = if case == "into_store" {
                LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store()
            } else { base };
            if case == "other identity" {
                store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 2).unwrap();
            }
            store.set_metadata("head", "old", 3).unwrap();
            store.mark_copied_in(4).unwrap();
            store.begin_index_job(5).unwrap();
            let reader = (case == "reader").then(|| Store::open_reader(store.path()).unwrap());
            let before_identity = store.recorded_identity().unwrap();
            let revision = store.revision().unwrap();
            let content = store.content_revision().unwrap();
            let count = store.write_count().unwrap();
            let mut changed = fields.clone();
            changed.commit = "different".into();
            let requested = if case == "other identity" { IdentityRecord::Graph(changed) } else { record.clone() };
            let permissions = std::fs::metadata(store.path()).unwrap().permissions();
            if case == "sealed" {
                let mut readonly = permissions.clone();
                readonly.set_readonly(true);
                std::fs::set_permissions(store.path(), readonly).unwrap();
            }
            let result = reader.as_ref().unwrap_or(&store).record_caught_up_recording(
                &[("head", "new"), ("other", "value")], &requested, 9,
            );
            if case == "sealed" { std::fs::set_permissions(store.path(), permissions).unwrap(); }
            let success = matches!(case, "writer" | "into_store");
            match case {
                "reader" | "sealed" => assert!(matches!(result, Err(StoreError::ReadOnly)), "{case}") ,
                "other identity" => assert!(matches!(result, Err(StoreError::IncompatibleStore { .. })), "{case}"),
                _ => assert!(result.is_ok(), "{case}: {result:?}"),
            }
            let raw = rusqlite::Connection::open(store.path()).unwrap();
            let rows: Vec<(String, String, i64)> = raw.prepare(
                "SELECT key, value, updated_at FROM project_metadata WHERE key IN ('head','other','copied_in') ORDER BY key",
            ).unwrap().query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).unwrap().map(Result::unwrap).collect();
            let expected = if success {
                vec![("copied_in".into(), "4".into(), 4), ("head".into(), "new".into(), 9), ("other".into(), "value".into(), 9)]
            } else {
                vec![("copied_in".into(), "4".into(), 4), ("head".into(), "old".into(), 3)]
            };
            assert_eq!(rows, expected, "{case}: metadata");
            assert_eq!(store.own_completion().unwrap(), IndexCompletion::Incomplete, "{case}");
            assert_eq!(store.write_count().unwrap(), count, "{case}");
            assert_eq!(store.content_revision().unwrap(), content, "{case}");
            assert_eq!(store.revision().unwrap() > revision, success, "{case}");
            let expected_identity = if success {
                Some(RecordedIdentity::Graph { identity: "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65".into(), fields })
            } else { before_identity };
            assert_eq!(store.recorded_identity().unwrap(), expected_identity, "{case}: identity");
            if case == "into_store" {
                let base = Store::open_reader(&base_path).unwrap();
                assert_eq!(base.metadata("head").unwrap().as_deref(), Some("base"), "{case}: base");
                assert_eq!(base.metadata("other").unwrap(), None, "{case}: base");
                assert_eq!(base.recorded_identity().unwrap(), base_identity, "{case}: base identity");
            }
        }
    }
}
