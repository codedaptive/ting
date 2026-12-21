// codechi:test zit
use super::builder_test_support::{idle_shared, indexed_repo, repo};
use super::hold_key::HoldKey;
use super::layer_state_of::layer_state_of;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::{JobKind, LayerState};
use ::store::{location::database_path, LayeredStore, Store};
use ::watch_sync::WatchSyncError;

#[test]
fn layer_state_of_reads_failure_while_state_is_locked() {
    let (shared, _recorded) = idle_shared("busy-layer");
    let root = repo("busy-layer-root");
    let base = indexed_repo("busy-layer-base");
    let opts = RegisterOptions {
        kind: Some(ProjectKind::Overlay),
        base: Some(base.to_string_lossy().into_owned()),
        ..Default::default()
    };
    register_project(&shared.options.state_dir, &root, &opts).unwrap();
    let key = HoldKey::of(&root, None);
    shared.lock().layer_failures.insert(key.clone(), "failed open".into());
    super::status_view_tests::assert_while_locked(
        &shared,
        || layer_state_of(&shared, &key.root, None),
        Ok(Some(LayerState::Failed { message: "failed open".into() })),
    );
}

mod integration {
    use super::*;

    mod gone_unregistered {
        use super::*;

        fn run(stored_failure: bool) {
            let (shared, _recorded) = idle_shared("gone-unregistered-layer");
            let root = repo("gone-unregistered-root");
            let key = HoldKey::of(&root, None);
            if stored_failure {
                shared.lock().layer_failures.insert(key.clone(), "stored failure".into());
            }
            drop(root);
            let expected = if stored_failure {
                Ok(Some(LayerState::Failed { message: "stored failure".into() }))
            } else {
                Err(WatchSyncError::Failed(format!("{} is not registered as an overlay", key.root)))
            };
            assert_eq!(layer_state_of(&shared, &key.root, None), expected);
        }

        macro_rules! cases {
            ($($name:ident: $stored:expr),+ $(,)?) => {
                $(#[test] fn $name() { run($stored); })+
            };
        }

        cases! {
            stored_failure: true,
            no_failure: false,
        }
    }

    #[test]
    fn layer_state_prioritizes_open_work_and_preserves_failures() {
        let (shared, _recorded) = idle_shared("layer-state");
        let root = repo("layer-state-root");
        let key = HoldKey::of(&root, None);
        let read = || layer_state_of(&shared, &key.root, None);
        assert_eq!(read(), Err(WatchSyncError::Failed(format!("{} is not registered as an overlay", key.root))));
        let base = indexed_repo("layer-state-base");
        let opts = RegisterOptions {
            kind: Some(ProjectKind::Overlay),
            base: Some(base.to_string_lossy().into_owned()),
            ..Default::default()
        };
        register_project(&shared.options.state_dir, &root, &opts).unwrap();
        assert_eq!(read(), Ok(None));
        let reader = Store::open_reader(&database_path(&base)).unwrap();
        let layer = LayeredStore::create(&database_path(&root), Box::new(reader)).unwrap();
        layer.finish_index_job(&Default::default(), &[], 1).unwrap();
        drop(layer);
        shared.lock().queue.enqueue(JobKind::Open, &key.root, Some("alt"), &[]).unwrap();
        assert_eq!(read(), Ok(Some(LayerState::Built)));
        let db = database_path(&root);
        let marked = rusqlite::Connection::open(&db)
            .unwrap()
            .execute(
                r#"UPDATE "_storagekit_migrations" SET "version" = 9 WHERE "kit_id" = ?1"#,
                [::store::schema::STORE_KIT_ID],
            )
            .unwrap();
        assert_eq!(marked, 1);
        let bytes = std::fs::read(&db).unwrap();
        assert_eq!(read(), Ok(Some(LayerState::OlderFormat)));
        assert_eq!(std::fs::read(&db).unwrap(), bytes);
        assert_eq!(shared.lock().queue.state().waiting.len(), 1);
        shared.lock().layer_builds_owed.insert(key.clone());
        assert_eq!(read(), Ok(Some(LayerState::Waiting {
            message: format!("the next open of {}, which queues its build", key.root),
        })));
        shared.lock().layer_builds_owed.remove(&key);
        shared.lock().queue.enqueue(JobKind::Open, &key.root, None, &[]).unwrap();
        assert_eq!(read(), Ok(Some(LayerState::Queued)));
        shared.lock().layer_failures.insert(key.clone(), "m".into());
        for _ in 0..2 {
            assert_eq!(read(), Ok(Some(LayerState::Failed { message: "m".into() })));
        }
        let mut state = shared.lock();
        let other = state.queue.lease_next().unwrap();
        state.queue.complete(&other.id).unwrap();
        state.queue.lease_next().unwrap();
        drop(state);
        assert_eq!(read(), Ok(Some(LayerState::Running)));
    }
}
