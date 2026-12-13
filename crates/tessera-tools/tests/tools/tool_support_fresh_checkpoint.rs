use ::tool_support::checkpoint::fresh_checkpoint;
use ::tool_support::project::test_project::TestProject;
use ::tool_protocol::{FreshSync, FreshSyncError};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

mod integration {
    use super::*;

    #[derive(Default)]
    struct RecordingSync(Mutex<Vec<PathBuf>>);

    impl FreshSync for RecordingSync {
        fn sync_now(&self, root: &Path) -> Result<usize, FreshSyncError> {
            self.0.lock().unwrap().push(root.to_path_buf());
            std::fs::remove_file(root.join("pending.rs")).unwrap();
            Ok(1)
        }
    }

    fn rit_fresh_checkpoint_syncs_pending_root_and_remeasures() {
        let project = TestProject::new("fresh-checkpoint-sync", &[], false);
        std::fs::write(project.root().join("pending.rs"), "fn pending() {}\n").unwrap();
        tool_protocol::contracts::fresh_sync::paths(&RecordingSync::default(), project.root(), &[], Err(FreshSyncError::NoBuilder));
        let sync = RecordingSync::default();

        let checkpoint = fresh_checkpoint(&project.open(), Some(&sync));

        assert_eq!(*sync.0.lock().unwrap(), vec![project.root().to_path_buf()]);
        assert_eq!(checkpoint.pending, Some(0));
        assert!(checkpoint.fresh);
        assert_eq!(checkpoint.sync_error, None);
    }

    fn rit_fresh_checkpoint_without_sync_reports_read_only_pending() {
        let project = TestProject::new("fresh-checkpoint-read-only", &[], false);
        std::fs::write(project.root().join("pending.rs"), "fn pending() {}\n").unwrap();

        let checkpoint = fresh_checkpoint(&project.open(), None);

        assert_eq!(checkpoint.pending, Some(1));
        assert!(!checkpoint.fresh);
        assert_eq!(checkpoint.sync_error.as_deref(), Some("this session holds the index read-only"));
    }

    fn zit_fresh_checkpoint_incomplete_index_is_not_fresh() {
        for (name, finish_then_begin) in [("incomplete", true), ("unrecorded", false)] {
            let repo = ::shared::test_support::TempDir::new(&format!("fresh-checkpoint-{name}"));
            std::fs::write(repo.join("indexed.rs"), "fn alpha() {}\n").unwrap();
            let store = ::store::Store::open_writer(&::store::location::database_path(&repo.path)).unwrap();
            let files = [::shared::FileRecord {
                path: "indexed.rs".into(),
                content_hash: "960b7ddc8ead20ef925e0e6ceedba3fcc8a872cf3e7c6b354620455014dd487a".into(),
                language: ::shared::Language::Rust,
                size: 14,
                modified_at: 1,
                indexed_at: 1,
                node_count: 0,
                errors: None,
                generated: Some(false),
            }];
            let batch = ::store::StoreBatch { files: &files, ..::store::StoreBatch::default() };
            if finish_then_begin {
                store.finish_index_job(&batch, &[], 1).unwrap();
                store.begin_index_job(2).unwrap();
            } else {
                store.write_batch(&batch).unwrap();
            }
            store.close().unwrap();

            let project = ::tool_support::project::IndexedProject::open(&repo.path).unwrap();
            let checkpoint = fresh_checkpoint(&project, None);

            assert_eq!(checkpoint.pending, None, "{name}");
            assert!(!checkpoint.fresh, "{name}");
            assert_eq!(checkpoint.sync_error.as_deref(), Some("this session holds the index read-only"), "{name}");
        }
    }

    fn rit_fresh_checkpoint_does_not_sync_when_nothing_is_pending() {
        let project = TestProject::new("fresh-checkpoint-empty", &[], false);
        let sync = RecordingSync::default();

        let checkpoint = fresh_checkpoint(&project.open(), Some(&sync));

        assert!(sync.0.lock().unwrap().is_empty());
        assert_eq!(checkpoint.pending, Some(0));
        assert!(checkpoint.fresh);
    }

    pub(crate) fn cases(cases: &mut crate::Cases) {
        scenarios!(cases;
            rit_fresh_checkpoint_syncs_pending_root_and_remeasures,
            rit_fresh_checkpoint_without_sync_reports_read_only_pending,
            zit_fresh_checkpoint_incomplete_index_is_not_fresh,
            rit_fresh_checkpoint_does_not_sync_when_nothing_is_pending,
        );
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    integration::cases(cases);
}
