// codechi:test zit
mod integration {
    use super::super::builder_test_support::{idle_shared, indexed_repo, repo};
    use super::super::hold::Hold;
    use super::super::hold_key::HoldKey;
    use super::super::hold_phase::HoldPhase;
    use super::super::queue_layer_builds_at_start::queue_layer_builds_at_start;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};
    use crate::JobKind;
    use ::store::{location::database_path, LayeredStore, MetadataWrites, Store};

    #[test]
    fn startup_queues_only_missing_layer_builds() {
        let base = indexed_repo("startup-base");
        Store::open_writer(&database_path(&base))
            .unwrap()
            .set_metadata(::index::INDEXED_AT_COMMIT_KEY, "abc", 1)
            .unwrap();
        for (name, count) in [
            ("missing", 1),
            ("built", 0),
            ("marked-after-finish", 1),
            ("old-format", 0),
            ("waiting", 1),
            ("held", 0),
            ("stopping", 0),
        ] {
            let (shared, _recorded) = idle_shared(name);
            let dir = &shared.options.state_dir;
            let root = repo(name);
            let key = HoldKey::of(&root, None);
            let opts = RegisterOptions {
                kind: Some(ProjectKind::Overlay),
                base: Some(base.to_string_lossy().into_owned()),
                ..Default::default()
            };
            register_project(dir, &root, &opts).unwrap();
            if matches!(name, "built" | "old-format" | "marked-after-finish") {
                let reader = Store::open_reader(&database_path(&base)).unwrap();
                let layer = LayeredStore::create(&database_path(&root), Box::new(reader)).unwrap();
                layer.finish_index_job(&Default::default(), &[], 1).unwrap();
                if name == "marked-after-finish" {
                    layer.set_metadata(::index::overlay::OVERLAY_BUILD_KEY, "1", 2).unwrap();
                }
            }
            if name == "old-format" {
                assert_eq!(
                    rusqlite::Connection::open(database_path(&root))
                        .unwrap()
                        .execute(
                            r#"UPDATE "_storagekit_migrations" SET "version" = 10 WHERE "kit_id" = ?1"#,
                            [::store::schema::STORE_KIT_ID],
                        )
                        .unwrap(),
                    1
                );
            }
            if name == "waiting" {
                shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
            }
            if name == "held" {
                shared.lock().holds.insert(key.clone(), Hold::opening(7));
            }
            shared.lock().stopping = name == "stopping";
            queue_layer_builds_at_start(&shared);
            let state = shared.lock();
            if name == "held" {
                assert_eq!(state.holds[&key].generation, 7);
            }
            let waiting = state.queue.state().waiting;
            assert_eq!(waiting.len(), count, "{name}");
            for job in waiting {
                assert_eq!((job.kind, job.root, job.folder), (JobKind::Open, key.root.clone(), key.folder.clone()));
                assert_eq!(state.holds[&key].phase, HoldPhase::Opening);
            }
        }
    }
}
