mod integration {
    use super::super::daemon_start_tests::engine;
    use super::super::{Daemon, ServerPaths};
    use crate::engine::Engine;
    use ::server_core::projects::{open_fake_project, OpenProjects};
    use ::server_core::protocol::ToolRegistry;
    use ::shared::test_repo::TempDir;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    #[test]
    fn zit_a_tick_runs_the_housekeeping_pass_until_stop_begins() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("housekeeping-tick");
        let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &tmp.path).unwrap();
        let mut daemon = Daemon::start(&paths, engine(), "1", None).unwrap();
        let passes = Arc::new(AtomicUsize::new(0));
        let counted = passes.clone();
        daemon.housekeeping.pass = Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        daemon.housekeeping_tick();
        assert_eq!(passes.load(Ordering::SeqCst), 1);
        daemon.stop();
        daemon.housekeeping_tick();
        assert_eq!(passes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn zit_a_tick_releases_each_held_root_whose_directory_or_index_is_gone() {
        let _measurements = ::repo_state::measurement_test_lock();
        let tmp = TempDir::new("housekeeping-tick-release");
        let (gone, unindexed, state) = (tmp.join("gone"), tmp.join("unindexed"), tmp.join("state"));
        for dir in [&gone, &unindexed, &state] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let released = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
        let told = released.clone();
        let projects = OpenProjects::new(open_fake_project(), None)
            .with_release_hook_in(Arc::new(move |root: &Path, _folder: Option<&str>| {
                told.lock().unwrap().push(root.to_path_buf())
            }));
        let paths = ServerPaths::for_state_dir(&crate::daemon::TING, &state).unwrap();
        let daemon = Daemon::start(&paths, Engine::new(ToolRegistry::new(), projects), "1", None).unwrap();
        daemon.engine.projects.open(&gone).unwrap();
        daemon.engine.projects.open(&unindexed).unwrap();
        std::fs::remove_dir(&gone).unwrap();
        daemon.housekeeping_tick();
        assert!(daemon.engine.projects.roots().is_empty());
        let mut told = released.lock().unwrap().clone();
        told.sort();
        let mut expected = vec![gone, unindexed];
        expected.sort();
        assert_eq!(told, expected);
        daemon.stop();
    }
}
