// codechi:test zit
use std::sync::{Arc, OnceLock};

use super::builder_test_support::{default_key, idle_shared, indexed_repo};
use super::early_watch::EarlyWatch;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::install::install;
use super::pre_install_buffer::PreInstallBuffer;
use super::pre_install_replay::PreInstallReplay;
use crate::JobKind;
use ::store::location::database_path;
use ::store::Store;
use ::watcher::ChangeSet;

mod integration {
    use super::*;
    use ::index::INDEXED_AT_COMMIT_KEY;
    use ::watcher::LineageWatch;

    #[test]
    fn install_queues_the_owed_work_and_settles_the_buffer() {
        let root = indexed_repo("install-root");
        let key = default_key(root.to_string_lossy());
        let store = Arc::new(Store::open_writer(&database_path(&root)).unwrap());
        for (case, owed, closed, paths, expected, caught_up, layer_owed) in [
            ("catch-up", true, false, vec![], Some(JobKind::CatchUp), false, false),
            ("buffered", false, false, vec!["a.rs", "b.rs"], Some(JobKind::WatchSync), true, false),
            ("idle", false, false, vec![], None, true, false),
            ("closed", true, true, vec![], None, false, false),
            ("layer-owed", false, false, vec![], None, true, true),
        ] {
            let (shared, _recorded) = idle_shared(case);
            let mut hold = Hold::opening(1);
            hold.closed = closed;
            shared.lock().holds.insert(key.clone(), hold);
            if layer_owed {
                shared.lock().layer_builds_owed.insert(key.clone());
            }
            let buffer = Arc::new(PreInstallBuffer::default());
            if !paths.is_empty() {
                assert!(buffer.offer(&ChangeSet {
                    changed: paths.iter().map(|path| path.to_string()).collect(),
                    ..ChangeSet::default()
                }));
            }
            let early = EarlyWatch {
                watch: None,
                lineage: None,
                kind: crate::WatchKind::Vcs,
                records: Arc::new(OnceLock::new()),
                buffer: buffer.clone(),
            };
            install(&shared, &key, 1, store.clone(), owed, early);
            let replay = buffer.wait_settled();
            let state = shared.lock();
            assert!(!state.layer_builds_owed.contains(&key), "{case}");
            let waiting = &state.queue.state().waiting;
            if closed {
                assert!(waiting.is_empty());
                assert_eq!(replay, PreInstallReplay::Lost(format!("{} was released by the index builder", key.root)));
                continue;
            }
            let hold = &state.holds[&key];
            assert_eq!(hold.phase, HoldPhase::Held, "{case}");
            assert_eq!(hold.watch_kind, Some(crate::WatchKind::Vcs), "{case}");
            assert!(hold.owner, "{case}");
            assert_eq!(hold.caught_up, caught_up, "{case}");
            assert!(!hold.catch_up_owed, "{case}");
            if let Some(kind) = expected {
                assert_eq!(waiting.len(), 1, "{case}");
                let job = &waiting[0];
                assert_eq!(job.kind, kind, "{case}");
                assert_eq!(job.root, key.root, "{case}");
                assert_eq!(job.paths, paths, "{case}");
                assert_eq!(replay, PreInstallReplay::Job(job.id.clone()), "{case}");
            } else {
                assert!(waiting.is_empty());
                assert_eq!(replay, PreInstallReplay::Nothing);
            }
        }
    }

    #[test]
    fn install_rechecks_a_watched_head_unless_catch_up_covers_it() {
        let root = indexed_repo("install-lineage-root");
        let key = default_key(root.to_string_lossy());
        let store = Arc::new(Store::open_writer(&database_path(&root)).unwrap());
        store.set_metadata(INDEXED_AT_COMMIT_KEY, "one", 1).unwrap();
        for (case, owed, expected) in [
            ("moved-head", false, JobKind::Sync),
            ("covered-by-catch-up", true, JobKind::CatchUp),
        ] {
            let (shared, _recorded) = idle_shared(case);
            shared.lock().holds.insert(key.clone(), Hold::opening(1));
            let early = EarlyWatch {
                watch: None,
                lineage: Some(LineageWatch::start(&[root.to_path_buf()], || {}).unwrap()),
                kind: crate::WatchKind::Filesystem,
                records: Arc::new(OnceLock::new()),
                buffer: Arc::new(PreInstallBuffer::default()),
            };
            install(&shared, &key, 1, store.clone(), owed, early);
            let state = shared.lock();
            let waiting = &state.queue.state().waiting;
            assert_eq!(waiting.len(), 1, "{case}");
            assert_eq!(waiting[0].kind, expected, "{case}");
            assert_eq!(waiting[0].root, key.root, "{case}");
        }
    }
}
