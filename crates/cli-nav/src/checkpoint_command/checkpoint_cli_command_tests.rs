// codechi:test rit
mod integration {
    use super::super::checkpoint_cli_command::CheckpointCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use index::{index_repo, IndexOptions};
    use search::search::corpus::SearchWriter;
    use server_core::projects::OpenProjects;
    use server_core::protocol::{
        CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, FreshSync, FreshSyncError, FreshSyncRace,
    };
    use shared::test_support::TempDir;
    use std::path::Path;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::Duration;
    use store::{location::database_path, Store};
    use tool_support::project::open_indexed_project;

    /// A builder handle that must not be asked: the index is already fresh.
    struct NoSyncExpected;

    impl FreshSync for NoSyncExpected {
        fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
            unreachable!("nothing is pending, so nothing syncs")
        }
    }

    /// A builder whose every sync is still running when its race ends: each race takes the whole time it is
    /// passed, and the sync's sender is kept, never sending, so the sync never ends.
    struct NeverEnds {
        running: Mutex<Vec<mpsc::Sender<Result<usize, FreshSyncError>>>>,
    }

    impl FreshSync for NeverEnds {
        fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
            unreachable!("the --fresh wait syncs through sync_racing")
        }

        fn sync_racing(&self, _: &Path, within: Duration) -> FreshSyncRace {
            std::thread::sleep(within);
            let (sender, settled) = mpsc::channel();
            self.running.lock().unwrap().push(sender);
            FreshSyncRace::StillRunning(settled)
        }
    }

    fn indexed() -> TempDir {
        let dir = TempDir::new("checkpoint-cli-command");
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/app.ts"), "export const x = 1;\n").unwrap();
        let db = database_path(&dir.path);
        let store = Store::open_writer(&db).unwrap();
        let mut sidecar = SearchWriter::open(&db).unwrap();
        let options = IndexOptions { threads: 1, files: Some(&::source_files::DiskFileSource), ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut sidecar, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        dir
    }

    fn answer(
        root: &Path,
        args: &[&str],
        env: &[(&str, &str)],
        fresh_sync: Option<Arc<dyn FreshSync>>,
    ) -> CliCommandAnswer {
        let request = CliCommandRequest {
            command: "checkpoint".into(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            folder: None,
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: env.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect(),
            stdin: None,
        };
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None));
        CheckpointCliCommand.answer(&CliCommandCall { status_registry: None, deadline: server_core::deadline::Deadline::unbounded(), not_read_in_time: Vec::new(), request: &request, index_root: root.to_path_buf(), projects, layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync, savings: None })
    }

    #[test]
    fn zit_checkpoint_cli_command_reports_waiting_references() {
        let fixture = tool_support::project::test_project::TestProject::new("checkpoint-waiting", &[], false);
        fixture.leave_unfinished(2);
        let read = answer(fixture.root(), &["-j"], &[], None);
        let value: serde_json::Value = serde_json::from_str(&read.stdout).unwrap();
        assert!(value.get("pending").is_some());
        assert_eq!(
            value["completeness"]["reasons"][0]["detail"],
            format!("the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution", fixture.root().display())
        );
    }

    #[test]
    fn zit_checkpoint_is_answered_from_the_index_root() {
        let dir = indexed();
        let read = answer(&dir.path, &["-j"], &[], None);
        assert_eq!((read.exit_code, read.stderr.as_str()), (0, ""), "{read:?}");
        let json: serde_json::Value = serde_json::from_str(read.stdout.trim_end()).unwrap();
        assert_eq!((json["pending"].clone(), json["fresh"].clone()), (serde_json::json!(0), serde_json::json!(true)));
        let keys: Vec<&str> = json.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys.last().copied(), Some("indexState"), "{read:?}");
        let folder = json["indexState"][0]["folder"].as_str().unwrap_or_else(|| panic!("{read:?}"));
        assert!(Path::new(folder).ends_with(dir.path.file_name().unwrap()), "the index root's own layer: {read:?}");
        let state = &json["indexState"][0];
        let index_line = format!("Index: {} write {}", state["revision"].as_str().unwrap_or("no revision"), state["writes"]);
        let text = answer(&dir.path, &[], &[], None);
        let lines: Vec<&str> = text.stdout.lines().collect();
        assert!(
            matches!(lines.as_slice(), [checkpoint, index] if checkpoint.starts_with("Checkpoint: ") && *index == index_line),
            "the Index line ends the text answer: {text:?}"
        );
        let fresh = answer(&dir.path, &["--fresh", "-j"], &[], Some(Arc::new(NoSyncExpected)));
        assert_eq!((fresh.exit_code, fresh.stderr.as_str()), (0, ""), "{fresh:?}");
        let no_builder = answer(&dir.path, &["--fresh"], &[], None);
        assert_eq!(no_builder, CliCommandAnswer {
            stdout: String::new(),
            stderr: format!("{} Checkpoint failed: this session holds the index read-only\n", ASCII_GLYPHS.err),
            exit_code: 1,
            ..Default::default()
        });
    }

    #[test]
    fn zit_refused_fresh_sync_reports_queued_and_running_builds() {
        use ::server_core::protocol::{building_note::building_note, queued_building_note, QueuePlace, QueuedPlace};

        struct Refused(Option<QueuePlace>);

        impl FreshSync for Refused {
            fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
                Err(FreshSyncError::Failed("not held".into()))
            }

            fn queued_place(&self) -> Option<QueuePlace> {
                self.0.clone()
            }
        }

        let dir = indexed();
        let root = &dir.path;
        std::fs::write(root.join("src/added.ts"), "export const y = 2;\n").unwrap();
        let env = [("CCTING_FRESH_TIMEOUT_MS", "5000")];
        let queued = queued_building_note(root, &QueuedPlace { jobs_ahead: 2, cold_builds_ahead: 0 });
        let running = building_note(root);
        for (place, note, expected) in [
            (
                QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 },
                &queued,
                serde_json::json!({"indexBuild":"queued","root":root,"queuePlace":2,"message":queued}),
            ),
            (
                QueuePlace::Running,
                &running,
                serde_json::json!({"indexBuild":"building","root":root,"message":running}),
            ),
        ] {
            let sync = Arc::new(Refused(Some(place.clone())));
            let text = answer(root, &["--fresh"], &env, Some(sync.clone()));
            assert_eq!((text.exit_code, text.stderr.as_str()), (0, ""), "{place:?}: {text:?}");
            assert_eq!(text.stdout, format!("{note}\n"), "{place:?}");
            let json = answer(root, &["--fresh", "-j"], &env, Some(sync));
            assert_eq!((json.exit_code, json.stderr.as_str()), (75, ""), "{place:?}: {json:?}");
            assert_eq!(serde_json::from_str::<serde_json::Value>(&json.stdout).unwrap(), expected, "{place:?}");
        }
        for place in [None, Some(QueuePlace::NotQueued)] {
            let reply = answer(root, &["--fresh"], &env, Some(Arc::new(Refused(place))));
            assert_eq!(reply.exit_code, 1, "{reply:?}");
            assert!(reply.stderr.contains("not held"), "{reply:?}");
        }
    }

    #[test]
    fn zit_fresh_sync_still_running_is_waited_for_up_to_the_settle_cap() {
        let dir = indexed();
        std::fs::write(dir.path.join("src/added.ts"), "export const y = 2;\n").unwrap();
        // The bound leaves the first count of pending files room on a loaded machine, so a sync is always raced; the
        // fake then takes the time left, and the 1 ms settle cap runs out on its sender that never sends.
        let env = [("CCTING_FRESH_TIMEOUT_MS", "5000"), ("CCTING_FRESH_SETTLE_TIMEOUT_MS", "1")];
        let never_ends = Arc::new(NeverEnds { running: Mutex::new(Vec::new()) });

        let fresh = answer(&dir.path, &["--fresh"], &env, Some(never_ends.clone()));

        assert_eq!(fresh.exit_code, 3, "{fresh:?}");
        assert!(
            fresh.stderr.contains(
                "The sync started by --fresh is still running after CCTING_FRESH_SETTLE_TIMEOUT_MS (1 ms); \
                 exiting; the sync keeps running in the Ting server's index builder.\n"
            ),
            "{fresh:?}"
        );
        assert_eq!(never_ends.running.lock().unwrap().len(), 1, "one sync started, still running");
    }
}
