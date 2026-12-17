// codechi:test rit
//! Tests of `refused_discard_outcome`. They write real lock files and a real SQLite database, so
//! they are integration tests.

mod integration {
    use super::super::builder_test_support::default_key;
    use std::path::Path;
    use std::time::Duration;

    use super::super::builder_test_support::idle_shared_with;
    use super::super::refused_discard_outcome::refused_discard_outcome;
    use super::super::root_key::root_key;
    use super::super::EnsureOutcome;
    use crate::JobKind;
    use ::host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
    use ::repo_state::git::temp_dir;
    use ::shared::test_pids::dead_pid;
    use ::store::location::database_path;

    /// Makes `root` a checkout whose build was killed before its store schema: a `.git` entry, a 0-byte database file
    /// and a `rebuild.pid` naming a dead process.
    fn killed_build(root: &Path) {
        std::fs::create_dir_all(root.join(".git")).unwrap();
        let db = database_path(root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::fs::write(db, []).unwrap();
        let record = format!("{{\"pid\":{},\"mode\":\"rebuild\",\"startedAt\":1}}\n", dead_pid());
        std::fs::write(writer_pid_path(root, REBUILD_LOCK_FILE), record).unwrap();
    }

    #[test]
    fn zit_a_refused_discard_answers_building_none_or_the_hold() {
        // (row, the root's key in `building`, `rebuild.pid` removed so the index is no longer abandoned, the answer
        // for the key, `open` jobs queued). Every row keeps the index.
        let rows: [(&str, bool, bool, fn(String) -> EnsureOutcome, usize); 3] = [
            ("building", true, false, |root| EnsureOutcome::Building { root }, 0),
            ("still abandoned", false, false, |_| EnsureOutcome::NoIndex { worktree: None, unbuilt: None }, 0),
            ("no longer abandoned", false, true, |root| EnsureOutcome::Ready { root }, 1),
        ];
        let mut failed = Vec::new();
        for (row, (name, building, finished, answer, opens)) in rows.into_iter().enumerate() {
            let root = temp_dir(&format!("refused-discard-{row}"));
            killed_build(&root);
            if finished {
                std::fs::remove_file(writer_pid_path(&root, REBUILD_LOCK_FILE)).unwrap();
            }
            let shared = idle_shared_with(&format!("refused-discard-{row}"), |options| {
                options.timing.open_wait = Duration::ZERO;
            })
            .0;
            let key = root_key(&root);
            if building {
                shared.lock().building.insert(default_key(&key));
            }
            let want = answer(key.clone());
            let got = refused_discard_outcome(&shared, &root, default_key(&key));
            let queued = shared.lock().queue.state().waiting.iter().filter(|job| job.kind == JobKind::Open).count();
            let kept = database_path(&root).is_file();
            if (&got, queued, kept) != (&want, opens, true) {
                failed.push(format!("{name}: expected ({want:?}, {opens}, true), got ({got:?}, {queued}, {kept})"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
