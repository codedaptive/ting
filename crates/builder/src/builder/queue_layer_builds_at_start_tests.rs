mod integration {
    use super::super::builder_test_support::{idle_shared, indexed_repo, repo};
    use super::super::hold_key::HoldKey;
    use super::super::hold_phase::HoldPhase;
    use super::super::queue_layer_builds_at_start::queue_layer_builds_at_start;
    use crate::registry::{drop_marker, register_project, ProjectKind, RegisterOptions};
    use crate::JobKind;
    use ::store::{location::database_path, LayeredStore, Store};

    #[test]
    fn startup_queues_only_missing_layer_builds() {
        let base = indexed_repo("startup-base");
        for (name, folder, count) in [("missing", None, 1), ("built", None, 0), ("waiting", None, 1), ("marked", Some("cg-alt"), 1)] {
            let (shared, _recorded) = idle_shared(name);
            let dir = &shared.options.state_dir;
            let root = repo(name);
            let key = HoldKey::of(&root, folder);
            let opts = RegisterOptions {
                kind: Some(ProjectKind::Overlay),
                base: Some(base.to_string_lossy().into_owned()),
                ..Default::default()
            };
            register_project(dir, &root, &opts).unwrap();
            let mut state = shared.lock();
            if name == "built" {
                let reader = Store::open_reader(&database_path(&base)).unwrap();
                LayeredStore::create(&database_path(&root), Box::new(reader)).unwrap();
            }
            if name == "waiting" {
                state.queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
            }
            if let Some(folder) = folder {
                std::fs::write(drop_marker(dir, &root), folder).unwrap();
            }
            queue_layer_builds_at_start(&mut state, dir).unwrap();
            let waiting = state.queue.state().waiting;
            assert_eq!(waiting.len(), count, "{name}");
            for job in waiting {
                assert_eq!((job.kind, job.root, job.folder), (JobKind::Open, key.root.clone(), key.folder.clone()));
                assert_eq!(state.holds[&key].phase, HoldPhase::Opening);
            }
        }
    }
}
