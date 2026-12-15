mod integration {
    use cli_nav_checkpoint::CheckpointCliCommand;
    use cli_support_terminal::{GlyphChoice, ASCII_GLYPHS};
    use tool_protocol::{
        CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, FreshSync, FreshSyncError, FreshSyncRace,
    };
    use std::path::Path;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::Duration;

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

    fn answer(
        project: &Arc<project_fake::FakeProject>,
        args: &[&str],
        env: &[(&str, &str)],
        fresh_sync: Option<Arc<dyn FreshSync>>,
    ) -> CliCommandAnswer {
        let root = Path::new("/repo");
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
        let mut table = project_fake::Table::default();
        table.register(None, project.clone());
        let projects = Arc::new(table);
        CheckpointCliCommand(|_, _| false).answer(&CliCommandCall { request: &request, index_root: root.to_path_buf(), projects, fresh_sync })
    }

    #[test]
    fn zit_checkpoint_is_answered_from_the_index_root() {
        // A completed empty job is fresh. A project with no job has unknown freshness.
        let project = Arc::new(project_fake::FakeProject::with_rows("/repo", &Default::default()).unwrap());
        let read = answer(&project, &["-j"], &[], None);
        assert_eq!((read.exit_code, read.stderr.as_str()), (0, ""), "{read:?}");
        let json: serde_json::Value = serde_json::from_str(read.stdout.trim_end()).unwrap();
        assert_eq!((json["pending"].clone(), json["fresh"].clone()), (serde_json::json!(0), serde_json::json!(true)));
        let keys: Vec<&str> = json.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(keys.last().copied(), Some("indexState"), "{read:?}");
        let folder = json["indexState"][0]["folder"].as_str().unwrap_or_else(|| panic!("{read:?}"));
        assert_eq!(folder, "", "the memory graph has no enclosing folder");
        let state = &json["indexState"][0];
        let index_line = format!("Index: {} write {}", state["revision"].as_str().unwrap_or("no revision"), state["writes"]);
        let text = answer(&project, &[], &[], None);
        let lines: Vec<&str> = text.stdout.lines().collect();
        assert!(
            matches!(lines.as_slice(), [checkpoint, index] if checkpoint.starts_with("Checkpoint: ") && *index == index_line),
            "the Index line ends the text answer: {text:?}"
        );
        tool_protocol::contracts::fresh_sync::paths(&NoSyncExpected, Path::new("/repo"), &[], Err(FreshSyncError::NoBuilder));
        let fresh = answer(&project, &["--fresh", "-j"], &[], Some(Arc::new(NoSyncExpected)));
        assert_eq!((fresh.exit_code, fresh.stderr.as_str()), (0, ""), "{fresh:?}");
        let no_builder = answer(&project, &["--fresh"], &[], None);
        assert_eq!(no_builder, CliCommandAnswer {
            stdout: String::new(),
            stderr: format!("{} Checkpoint failed: this session holds the index read-only\n", ASCII_GLYPHS.err),
            exit_code: 1,
        });
    }

    #[test]
    fn an_unrecorded_job_reports_unknown_pending_and_incomplete_results() {
        let project = Arc::new(project_fake::FakeProject::new("/repo"));
        let read = answer(&project, &["-j"], &[], None);
        assert_eq!((read.exit_code, read.stderr.as_str()), (3, ""));
        let json: serde_json::Value = serde_json::from_str(&read.stdout).unwrap();
        assert_eq!(json.get("pending"), Some(&serde_json::Value::Null));
        assert_eq!(json["fresh"], false);
        assert_eq!(json["completeness"]["reasons"][0]["kind"], "incomplete-index");
        assert_eq!(json["indexState"][0]["writes"], 0);
    }

    #[test]
    fn zit_fresh_sync_still_running_is_waited_for_up_to_the_settle_cap() {
        let mut pending = project_fake::FakeProject::with_rows("/repo", &Default::default()).unwrap();
        pending.put("src/added.ts", "export const y = 2;\n");
        let project = Arc::new(pending);
        // The bound leaves the first count of pending files room on a loaded machine, so a sync is always raced; the
        // fake then takes the time left, and the 1 ms settle cap runs out on its sender that never sends.
        let env = [("CCTING_FRESH_TIMEOUT_MS", "5000"), ("CCTING_FRESH_SETTLE_TIMEOUT_MS", "1")];
        drop(tool_protocol::contracts::fresh_sync::pending(
            &NeverEnds { running: Mutex::default() }, Path::new("/repo"), Duration::ZERO,
        ));
        let never_ends = Arc::new(NeverEnds { running: Mutex::new(Vec::new()) });

        let fresh = answer(&project, &["--fresh"], &env, Some(never_ends.clone()));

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
