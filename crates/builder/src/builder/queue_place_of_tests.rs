// codechi:test zit
use super::builder_test_support::{idle_shared, indexed_repo};
use ::store::location::database_path;
use super::queue_place_of::queue_place_of;
use super::QueuePlace;
use crate::JobKind;

#[test]
fn queue_place_of_reads_waiting_build_while_state_is_locked() {
    let (shared, _recorded) = idle_shared("busy-place");
    shared.lock().queue.enqueue(JobKind::ColdBuild, "/one", None, &[]).unwrap();
    super::status_view_tests::assert_while_locked(
        &shared,
        || queue_place_of(&shared, "/one", None),
        QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 },
    );
}

mod integration {
    use super::*;

    #[test]
    fn zit_queue_place_of_tracks_the_root_and_folder_through_lease() {
        let (shared, _recorded) = idle_shared("queue-place-of");
        let folder = Some("cg-alt");
        {
            let mut state = shared.lock();
            state.queue.enqueue(JobKind::ColdBuild, "/one", None, &[]).unwrap();
            state.queue.lease_next().unwrap();
            state.queue.enqueue(JobKind::ColdBuild, "/four", None, &[]).unwrap();
            state.queue.enqueue(JobKind::ColdBuild, "/two", folder, &[]).unwrap();
            let rebuild = state.queue.enqueue(JobKind::ColdBuild, "/three", None, &[]).unwrap();
            state.rebuild_jobs.insert(rebuild);
        }
        for (root, folder, expected) in [
            ("/three", None, QueuePlace::NotQueued),
            ("/two", None, QueuePlace::NotQueued),
            ("/one", None, QueuePlace::Running),
            ("/four", None, QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 }),
            ("/two", folder, QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 1 }),
        ] {
            assert_eq!(queue_place_of(&shared, root, folder), expected, "{root} {folder:?}");
        }
    }

    #[test]
    fn zit_queue_place_of_an_older_format_index_reads_only_its_format() {
        let (shared, _recorded) = idle_shared("queue-place-older");
        let root = indexed_repo("queue-place-older-root");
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
        let root = root.to_string_lossy();
        assert_eq!(queue_place_of(&shared, &root, None), QueuePlace::OlderFormat);
        assert_eq!(std::fs::read(&db).unwrap(), bytes);
        assert!(shared.lock().queue.state().waiting.is_empty());
    }
}
