#[test]
fn zut_status_exits_zero_with_guidance() {
    use ::server_core::protocol::CliCommand;

    assert!(super::StatusCliCommand::default().exits_zero_with_guidance());
}

#[test]
fn status_deadline_fence_and_late_open() {
    use super::StatusCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use server_core::deadline::{Clock, Deadline};
    use server_core::projects::{open_fake_project, OpenProjects};
    use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest, LayerState};
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    struct FakeClock(Mutex<Instant>);
    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            *self.0.lock().unwrap()
        }
    }

    let root = Path::new("/repo");
    for (held, json) in [(true, false), (true, true), (false, false), (false, true)] {
        let request = CliCommandRequest {
            command: "status".into(),
            args: if json { vec!["-j".into()] } else { vec![] },
            launch_dir: root.into(),
            start: root.into(),
            start_is_root: false,
            folder: Some(".custom".into()),
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: Default::default(),
            stdin: None,
        };
        let opens = Arc::new(AtomicUsize::new(0));
        let hooks = opens.clone();
        let named = opens.clone();
        let (gate, wait) = mpsc::channel::<()>();
        let wait = Mutex::new(wait);
        let projects = Arc::new(OpenProjects::new(open_fake_project(), None)
            .with_open_hook(Arc::new(move |_, _| { hooks.fetch_add(1, Ordering::SeqCst); }))
            .with_status_opener(Arc::new(move |path, _| {
                named.fetch_add(1, Ordering::SeqCst);
                let _ = wait.lock().unwrap().recv();
                Ok(open_fake_project()(path)?)
            })));
        let clock = Arc::new(FakeClock(Mutex::new(Instant::now())));
        let deadline = Deadline::after(clock.clone(), Duration::from_millis(250));
        *clock.0.lock().unwrap() += Duration::from_millis(300);
        let answer = || StatusCliCommand::default().answer(&CliCommandCall {
            status_registry: None,
            request: &request,
            index_root: root.into(),
            projects: projects.clone(),
            layer_state: held.then_some(LayerState::Running),
            queue_place: None,
            index_built: None,
            rebuild_in_progress: false,
            fresh_sync: None,
            savings: None,
            deadline,
            not_read_in_time: vec![],
        });
        let result = if held {
            projects.release_fenced_in(root, request.folder.as_deref(), answer)
        } else {
            answer()
        };
        drop(gate);
        assert_eq!(result.exit_code, 0, "{result:?}");
        if held {
            assert_eq!(opens.load(Ordering::SeqCst), 0);
        }
        if json {
            let value: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
            assert_eq!(value["projectPath"], "/repo");
            if held {
                assert_eq!(value["indexJob"], "rebuildingOrRemoving");
            } else {
                assert!(value["index"].is_object());
                assert!(value["index"]["state"].is_null());
                let unread = value["notReadInTime"].as_array().unwrap();
                assert!(!unread.iter().any(|part| part == "index"));
                assert!(unread.iter().any(|part| part == "indexState"));
            }
        } else if held {
            assert!(result.stdout.contains("Index is being rebuilt or removed"));
        } else {
            assert!(result.stdout.contains("Index:   unknown, built with unknown (extraction unknown)"));
            assert!(
                result.stdout.ends_with("Not read in time: counts, file health, changes on disk, index file, worktree check, index state\n"),
                "{}", result.stdout
            );
        }
    }
}

#[test]
fn status_deadline_answers_null_index_facts_unnamed_whether_late_or_absent() {
    use super::status_metadata_read::StatusMetadataRead;
    use cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS, PLAIN_COLORS};
    use index::IndexBuildFacts;
    use server_core::deadline::{Clock, Deadline};
    use server_core::projects::{open_fake_project, OpenProjects};
    use server_core::protocol::{CliCommandCall, CliCommandRequest};
    use std::path::Path;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    struct FakeClock(Instant, Option<Mutex<mpsc::Receiver<()>>>);
    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            if let Some(done) = &self.1 { let _ = done.lock().unwrap().recv(); }
            self.0
        }
    }
    struct StandIn {
        wait: Option<Mutex<mpsc::Receiver<()>>>,
        done: mpsc::Sender<()>,
    }
    impl StatusMetadataRead for StandIn {
        fn read_build_facts(&self, _: &Path, _: Option<&str>) -> Option<IndexBuildFacts> {
            if let Some(wait) = &self.wait { let _ = wait.lock().unwrap().recv(); }
            thread_local! {
                static UNTIL_RESULT_SENT: std::cell::OnceCell<mpsc::Sender<()>> = const { std::cell::OnceCell::new() };
            }
            UNTIL_RESULT_SENT.with(|slot| slot.set(self.done.clone()).unwrap());
            None
        }
    }

    for (late, json) in [(true, true), (true, false), (false, true), (false, false)] {
        let glyphs = Glyphs { colors: PLAIN_COLORS, ..ASCII_GLYPHS };
        let request = CliCommandRequest {
            command: "status".into(), args: vec![], launch_dir: "/repo".into(), start: "/repo".into(),
            start_is_root: false, folder: Some(".custom".into()), glyphs: serde_json::json!(GlyphChoice::of(&glyphs)),
            env: Default::default(), stdin: None,
        };
        let (open_gate, open_wait) = mpsc::channel::<()>();
        let open_wait = Mutex::new(open_wait);
        let projects = OpenProjects::new(open_fake_project(), None).with_status_opener(Arc::new(move |path, _| {
            let _ = open_wait.lock().unwrap().recv();
            Ok(open_fake_project()(path)?)
        }));
        let (metadata_gate, metadata_wait) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let start = Instant::now();
        let call = CliCommandCall {
            status_registry: None, request: &request, index_root: "/repo".into(), projects: Arc::new(projects),
            layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync: None,
            savings: None,
            deadline: Deadline::since(Arc::new(FakeClock(start + Duration::from_millis(300), (!late).then(|| Mutex::new(finished)))), start, Duration::from_millis(250)),
            not_read_in_time: vec![],
        };
        let metadata = StandIn { wait: late.then(|| Mutex::new(metadata_wait)), done };
        let mut out = Vec::new();
        super::status_cli_command::report(&call, Arc::new(metadata), json, &glyphs, &mut out).unwrap();
        drop(metadata_gate);
        drop(open_gate);
        if json {
            let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
            let unread = value["notReadInTime"].as_array().unwrap();
            for key in ["builtWithVersion", "builtWithExtractionVersion", "state"] {
                assert!(!unread.iter().any(|part| part == key), "late={late}, {key}: {value}");
                assert_eq!(value["index"].get(key), Some(&serde_json::Value::Null), "late={late}, {key}: {value}");
            }
            assert!(value["index"].get("currentExtractionVersion").is_some(), "{value}");
            assert!(value["index"].get("currentStoreFormat").is_some(), "{value}");
        } else {
            let text = String::from_utf8(out).unwrap();
            let line = text.lines().find(|line| line.starts_with("Not read in time:")).unwrap();
            assert!(!line.contains("index format and state"), "late={late}: {text}");
        }
    }
}

#[test]
fn status_deadline_reports_available_metadata_when_open_is_late() {
    for (available, built, stacked) in [(true, false, false), (false, false, false), (true, true, true)] {
        check_late_open(available, built, stacked);
    }
}

fn check_late_open(available: bool, built: bool, stacked: bool) {
    use super::status_metadata_read::StatusMetadataRead;
    use cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS, PLAIN_COLORS};
    use index::{IndexBuildFacts, IndexState};
    use server_core::deadline::{Clock, Deadline};
    use server_core::projects::{open_fake_project, OpenProjects};
    use server_core::protocol::{CliCommandCall, CliCommandRequest};
    use std::path::Path;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    struct FakeClock(Instant, Mutex<mpsc::Receiver<()>>);
    impl Clock for FakeClock {
        fn now(&self) -> Instant {
            let _ = self.1.lock().unwrap().recv();
            self.0
        }
    }
    struct StandIn(Option<IndexBuildFacts>, mpsc::Sender<()>);
    impl StatusMetadataRead for StandIn {
        fn read_build_facts(&self, _: &Path, _: Option<&str>) -> Option<IndexBuildFacts> {
            thread_local! {
                static UNTIL_RESULT_SENT: std::cell::OnceCell<mpsc::Sender<()>> = const { std::cell::OnceCell::new() };
            }
            UNTIL_RESULT_SENT.with(|slot| slot.set(self.1.clone()).unwrap());
            self.0.clone()
        }
    }

    for json in [false, true] {
        let glyphs = Glyphs { colors: PLAIN_COLORS, ..ASCII_GLYPHS };
        let request = CliCommandRequest {
            command: "status".into(), args: vec![], launch_dir: "/repo".into(), start: "/repo".into(),
            start_is_root: false, folder: Some(".custom".into()), glyphs: serde_json::json!(GlyphChoice::of(&glyphs)),
            env: Default::default(), stdin: None,
        };

        let (gate, wait) = mpsc::channel::<()>();
        let wait = Mutex::new(wait);
        let projects = OpenProjects::new(open_fake_project(), None).with_status_opener(Arc::new(move |path, _| {
            let _ = wait.lock().unwrap().recv();
            Ok(open_fake_project()(path)?)
        }));
        let (reading, finished) = mpsc::channel();
        let start = Instant::now();
        let clock = FakeClock(start + Duration::from_millis(300), Mutex::new(finished));
        let call = CliCommandCall {
            status_registry: None,
            request: &request, index_root: "/repo".into(), projects: Arc::new(projects),
            layer_state: built.then_some(server_core::protocol::LayerState::Built),
            queue_place: None, index_built: None, rebuild_in_progress: false, fresh_sync: None,
            savings: None,
            deadline: Deadline::since(Arc::new(clock), start, Duration::from_millis(250)), not_read_in_time: vec![],
        };
        let facts = available.then(|| IndexBuildFacts {
            state: Some(IndexState::Complete), built_with_version: Some("1.1.3".into()),
            built_with_extraction_version: Some(12), stale: false,
        });
        let mut out = Vec::new();
        super::status_cli_command::report(&call, Arc::new(StandIn(facts, reading)), json, &glyphs, &mut out).unwrap();
        drop(gate);
        if json {
            let value: serde_json::Value = serde_json::from_slice(&out).unwrap();
            let late = value["notReadInTime"].as_array().unwrap();
            assert!(value.get("indexState").is_none(), "{value}");
            assert!(late.iter().any(|key| key == "indexState"), "{value}");
            if available {
                if stacked {
                    assert_eq!(value["index"].get("state"), Some(&serde_json::Value::Null));
                    assert!(value.get("completeness").is_none());
                } else {
                    assert_eq!(value["index"]["state"], "complete");
                }
                assert_eq!(value["index"]["builtWithVersion"], "1.1.3");
                assert!(!late.iter().any(|key| key == "index"));
                assert!(late.iter().any(|key| key == "fileCount"));
            } else {
                assert!(value["index"].is_object());
                assert!(value["index"]["state"].is_null());
                assert!(!late.iter().any(|key| key == "index"));
            }
        } else {
            let text = String::from_utf8(out).unwrap();
            assert!(text.lines().find(|line| line.starts_with("Not read in time:")).is_some_and(|line| line.ends_with(", index state")), "{text}");
            if available {
                if stacked {
                    assert!(text.contains("Index:   unknown, built with 1.1.3 (extraction 12)"));
                    assert!(!text.contains("May be missing edges"));
                    assert!(!text.contains("incomplete-index"));
                    assert!(text.ends_with("Not read in time: counts, file health, changes on disk, index file, worktree check, index state\n"));
                } else {
                    assert!(text.contains("Index:   complete, built with 1.1.3 (extraction 12)"));
                }
                assert!(text.contains("Not read in time: counts"));
                assert!(!text.contains("index format and state"));
            } else {
                assert!(text.contains("Index:   unknown, built with unknown (extraction unknown)"));
                assert!(text.contains("Not read in time: counts"));
                assert!(!text.contains("index format and state"));
                assert!(!text.contains("layer states"));
            }
        }
    }
}

// codechi:test rit
mod integration {
    use super::super::status_cli_command::StatusCliCommand;
    use cli_support::{GlyphChoice, ASCII_GLYPHS};
    use index::{index_repo, IndexOptions, NoSearchSink};
    use server_core::projects::OpenProjects;
    use server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
    use shared::test_support::TempDir;
    use std::path::Path;
    use std::sync::Arc;
    use store::location::{database_path, database_path_in};
    use store::Store;
    use tool_support::project::{open_indexed_project, open_indexed_project_in};

    #[test]
    fn status_open_busy_until_the_deadline_answers_the_unread_parts() {
        use cli_support::{GlyphChoice, ASCII_GLYPHS};
        use server_core::deadline::{Clock, Deadline};
        use server_core::projects::{open_fake_project, OpenProjects, StatusOpenError};
        use server_core::protocol::{CliCommand, CliCommandCall, CliCommandRequest};
        use std::path::Path;
        use std::sync::{Arc, Mutex};
        use std::time::{Duration, Instant};
        use store::location::database_path_in;

        struct FakeClock(Mutex<Instant>);
        impl Clock for FakeClock {
            fn now(&self) -> Instant {
                let mut now = self.0.lock().unwrap();
                let current = *now;
                *now += Duration::from_secs(1);
                current
            }
        }

        let root = Path::new("/repo");
        for json in [false, true] {
            let request = CliCommandRequest {
                command: "status".into(),
                args: if json { vec!["-j".into()] } else { vec![] },
                launch_dir: root.into(), start: root.into(), start_is_root: false,
                folder: Some(".custom".into()), glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
                env: Default::default(), stdin: None,
            };
            let opens = Arc::new(AtomicUsize::new(0));
            let attempts = opens.clone();
            let (retried, retry) = std::sync::mpsc::channel();
            let projects = OpenProjects::new(open_fake_project(), None).with_status_opener(Arc::new(move |path, folder| {
                if attempts.fetch_add(1, Ordering::SeqCst) == 1 {
                    let _ = retried.send(());
                }
                Err(StatusOpenError {
                    message: format!(
                        "Could not open the Ting database at {}: index database: backend error: admission: classify: database is locked.",
                        database_path_in(path, folder).display()
                    ),
                    busy: true,
                })
            }));
            let deadline = Deadline::after(Arc::new(FakeClock(Mutex::new(Instant::now()))), Duration::from_secs(30));
            let result = StatusCliCommand::default().answer(&CliCommandCall {
                status_registry: None, request: &request, index_root: root.into(), projects: Arc::new(projects),
                layer_state: None, queue_place: None, index_built: None, rebuild_in_progress: false,
                fresh_sync: None, savings: None, deadline, not_read_in_time: vec![],
            });
            let _ = retry.recv();
            let opens = opens.load(Ordering::SeqCst);
            assert!(opens > 1, "json={json}: expected a busy retry, got {opens} opens");
            assert_eq!(result.exit_code, 0, "json={json}: {result:?}");
            assert!(!result.stderr.contains("Failed to get status"), "json={json}: {result:?}");
            if json {
                let value: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
                let unread = value["notReadInTime"].as_array().unwrap();
                assert!(!unread.is_empty(), "{value}");
                assert!(unread.iter().any(|part| part == "fileCount"), "{value}");
                assert!(value["index"].is_object(), "{value}");
                assert_eq!(value["index"].get("state"), Some(&serde_json::Value::Null), "{value}");
                for key in ["index", "indexState", "builtWithVersion", "builtWithExtractionVersion", "state"] {
                    assert!(!unread.iter().any(|part| part == key), "{key}: {value}");
                }
            } else {
                assert!(result.stdout.contains("Index:   unknown, built with unknown (extraction unknown)"), "{}", result.stdout);
                assert!(result.stdout.lines().any(|line| line == "Format:  unknown"), "{}", result.stdout);
                let line = result.stdout.lines().find(|line| line.starts_with("Not read in time:")).unwrap();
                assert!(!line.contains("index format and state"), "{}", result.stdout);
                assert!(!line.contains("index state"), "{}", result.stdout);
            }
        }
    }

    #[test]
    fn status_opens_a_plain_index_and_reports_a_missing_one() {
        use server_core::projects::open_status_project;

        let dir = indexed();
        let project = open_status_project(&dir.path, &[], None, None).unwrap();
        assert!(project.store.write_count().unwrap() > 0);
        let missing = TempDir::new("missing-status-index");
        let error = open_status_project(&missing.path, &[], None, None).err().unwrap();
        assert!(error.message.starts_with("Could not open the Ting database at"), "{}", error.message);
    }

    #[test]
    fn status_reports_waiting_references_in_text_and_json() {
        let fixture = tool_support::project::test_project::TestProject::new("status-waiting", &[], false);
        fixture.leave_unfinished(2);
        let detail = format!("the index's last build or sync did not finish in {}, and a sync is finishing it: 2 references wait for resolution", fixture.root().display());
        assert!(answer(fixture.root(), &[]).stdout.contains(&detail));
        let report: serde_json::Value = serde_json::from_str(&answer(fixture.root(), &["--json"]).stdout).unwrap();
        assert_eq!(report["completeness"]["reasons"][0]["detail"], detail);
    }

    fn indexed() -> TempDir {
        let dir = TempDir::new("status-cli-command");
        index_at(&dir, &database_path(&dir.path));
        dir
    }

    /// Indexes the one-source-file project in `dir` into the database at `db`.
    fn index_at(dir: &TempDir, db: &Path) {
        std::fs::create_dir(dir.path.join("src")).unwrap();
        std::fs::write(dir.path.join("src/app.ts"), "export const x = 1;\n").unwrap();
        let store = Store::open_writer(db).unwrap();
        let options = IndexOptions { threads: 1, ..IndexOptions::default() };
        assert!(index_repo(&dir.path, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
    }

    /// Whether `stderr` is status's failure to open the database, in tool-support's wording.
    fn opens_no_database(stderr: &str) -> bool {
        stderr.starts_with("[ERR] Failed to get status: Could not open the Ting database at")
    }

    fn answer(root: &Path, args: &[&str]) -> CliCommandAnswer {
        answer_in(root, args, None)
    }

    fn answer_in(root: &Path, args: &[&str], folder: Option<&str>) -> CliCommandAnswer {
        answer_with_state(root, args, folder, None, None, false)
    }

    use server_core::protocol::{LayerState, QueuePlace};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn status_request(root: &Path, args: &[&str], folder: Option<&str>) -> CliCommandRequest {
        CliCommandRequest {
            command: "status".into(),
            args: args.iter().map(|arg| arg.to_string()).collect(),
            launch_dir: root.to_path_buf(),
            start: root.to_path_buf(),
            start_is_root: false,
            folder: folder.map(str::to_string),
            glyphs: serde_json::json!(GlyphChoice::of(&ASCII_GLYPHS)),
            env: Default::default(),
            stdin: None,
        }
    }

    fn answer_with_state(
        root: &Path, args: &[&str], folder: Option<&str>, layer_state: Option<LayerState>,
        queue_place: Option<QueuePlace>, fenced: bool,
    ) -> CliCommandAnswer {
        let request = status_request(root, args, folder);
        let hooks = Arc::new(AtomicUsize::new(0));
        let recorded = hooks.clone();
        let projects = OpenProjects::new(Arc::new(open_indexed_project), None)
            .with_opener_in(Arc::new(|root, name| open_indexed_project_in(root, Some(name))))
            .with_open_hook(Arc::new(move |_, _| { recorded.fetch_add(1, Ordering::SeqCst); }));
        let projects = Arc::new(projects);
        let answer = || StatusCliCommand::default().answer(&CliCommandCall {
            status_registry: None,
            request: &request,
            index_root: root.to_path_buf(),
            projects: projects.clone(),
            layer_state,
            queue_place,
            index_built: None,
            rebuild_in_progress: false,
            fresh_sync: None,
            savings: None,
            deadline: server_core::deadline::Deadline::unbounded(),
            not_read_in_time: vec![],
        });
        let answer = if fenced { projects.release_fenced_in(root, folder, answer) } else { answer() };
        assert_eq!(hooks.load(Ordering::SeqCst), 0);
        answer
    }

    #[test]
    fn status_uses_the_picks_built_answer_while_the_layer_builds() {
        let dir = indexed();
        let checks = Arc::new(AtomicUsize::new(0));
        let recorded = checks.clone();
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None)
            .with_built_check(Arc::new(move |_, _| {
                recorded.fetch_add(1, Ordering::SeqCst);
                false
            })));
        let request = status_request(&dir.path, &["-j"], None);
        let answer = StatusCliCommand.answer(&CliCommandCall {
            status_registry: None,
            request: &request, index_root: dir.path.clone(), projects,
            layer_state: Some(LayerState::Running), queue_place: None,
            index_built: Some(true), rebuild_in_progress: false,
            fresh_sync: None, savings: None, deadline: server_core::deadline::Deadline::unbounded(),
            not_read_in_time: vec![],
        });
        assert_eq!(answer.exit_code, 0, "{answer:?}");
        let report: serde_json::Value = serde_json::from_str(&answer.stdout).unwrap();
        assert_eq!(report["fileCount"], 1, "{report}");
        assert_eq!(checks.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn status_opened_in_this_call_skips_the_built_check() {
        use server_core::deadline::{Clock, Deadline};
        use std::time::{Duration, Instant};

        struct RealClock;
        impl Clock for RealClock {
            fn now(&self) -> Instant { Instant::now() }
        }

        let dir = indexed();
        let checks = Arc::new(AtomicUsize::new(0));
        let recorded = checks.clone();
        let projects = Arc::new(OpenProjects::new(Arc::new(open_indexed_project), None)
            .with_built_check(Arc::new(move |_, _| {
                recorded.fetch_add(1, Ordering::SeqCst);
                false
            })));
        let deadline = Deadline::since(Arc::new(RealClock), Instant::now() - Duration::from_secs(1), Duration::from_secs(3600));
        projects.open_status_in(&dir.path, None, None).unwrap().unwrap();
        let request = status_request(&dir.path, &["-j"], None);
        let answer = StatusCliCommand.answer(&CliCommandCall {
            status_registry: None,
            request: &request, index_root: dir.path.clone(), projects,
            layer_state: Some(LayerState::Running), queue_place: None,
            index_built: None, rebuild_in_progress: false,
            fresh_sync: None, savings: None, deadline, not_read_in_time: vec![],
        });
        assert_eq!(answer.exit_code, 0, "{answer:?}");
        let report: serde_json::Value = serde_json::from_str(&answer.stdout).unwrap();
        assert_eq!(report["fileCount"], 1, "{report}");
        assert_eq!(checks.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn status_reads_in_full_during_a_shared_open() {
        use server_core::deadline::{resolve_status_deadline, Clock, Deadline};
        use std::sync::{mpsc, Mutex};
        use std::time::Instant;

        struct RealClock;
        impl Clock for RealClock {
            fn now(&self) -> Instant {
                Instant::now()
            }
        }

        let dir = indexed();
        let root = &dir.path;
        let (entered, ready) = mpsc::channel();
        let (release, wait) = mpsc::channel::<()>();
        let wait = Mutex::new(wait);
        let opens = AtomicUsize::new(0);
        let projects = Arc::new(OpenProjects::new(Arc::new(move |root| {
            if opens.fetch_add(1, Ordering::SeqCst) == 0 {
                entered.send(()).unwrap();
                let _ = wait.lock().unwrap().recv();
            }
            open_indexed_project(root)
        }), None));
        std::thread::scope(|scope| {
            scope.spawn(|| projects.open_in(root, None).unwrap());
            ready.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
            let answer = StatusCliCommand.answer(&CliCommandCall {
                status_registry: None,
                request: &status_request(root, &[], None),
                index_root: root.to_path_buf(),
                projects: projects.clone(),
                layer_state: None,
                queue_place: None,
                index_built: None,
                rebuild_in_progress: false,
                fresh_sync: None,
                savings: None,
                deadline: Deadline::after(Arc::new(RealClock), resolve_status_deadline(None)),
                not_read_in_time: vec![],
            });
            release.send(()).unwrap();
            assert_eq!(answer.exit_code, 0, "{answer:?}");
            assert!(!answer.stdout.contains("Not read in time"), "{answer:?}");
            assert!(answer.stdout.contains("Index Statistics:"), "{answer:?}");
        });
    }

    #[test]
    fn status_reports_layer_build_without_catching_up() {
        use serde_json::{Value, json};
        use LayerState::*;
        assert!(StatusCliCommand::default().answers_without_builder());
        let index = indexed();
        let empty = TempDir::new("failed-first-build");
        let failed = Failed { message: "boom".into() };
        for (root, state, has_facts, build) in [
            (&index.path, Queued, true, json!({"state":"queued"})),
            (&index.path, Running, true, json!({"state":"running"})),
            (&index.path, Built, true, json!({"state":"built"})),
            (&index.path, failed.clone(), true, json!({"state":"failed","message":"boom"})),
            (&empty.path, Queued, false, json!({"state":"queued"})),
            (&empty.path, Running, false, json!({"state":"running"})),
            (&empty.path, failed, false, json!({"state":"failed","message":"boom"})),
        ] {
            let json = answer_with_state(root, &["-j"], None, Some(state.clone()), None, false);
            assert_eq!(json.exit_code, 0, "{json:?}");
            let report: Value = serde_json::from_str(&json.stdout).unwrap();
            assert_eq!(report["initialized"], true);
            assert_eq!(report.get("fileCount").is_some(), has_facts);
            assert_eq!(report["layerBuild"], build);
            if !has_facts || matches!(state, Failed { .. }) {
                let text = answer_with_state(root, &[], None, Some(state.clone()), None, false);
                assert_eq!(text.exit_code, 0, "{text:?}");
                assert!(!text.stdout.contains("Not initialized"));
                assert_eq!(text.stdout.contains("Index Statistics:"), has_facts);
                let line = match state {
                    Queued => "Layer build: queued\n",
                    Running => "Layer build: building\n",
                    Failed { .. } => "[ERR] Layer build: failed: boom\n",
                    Built | OlderFormat => unreachable!(),
                };
                assert!(text.stdout.ends_with(line));
            }
        }
    }

    #[test]
    fn fenced_status_never_opens_the_index() {
        let tmp = TempDir::new("fenced-status");
        let answer = answer_with_state(&tmp.path, &["-j"], None, None, None, true);
        assert_eq!(answer.exit_code, 0);
        let value: serde_json::Value = serde_json::from_str(&answer.stdout).unwrap();
        assert_eq!(value["indexJob"], "rebuildingOrRemoving");
        assert_eq!(value["completeness"], serde_json::json!({
            "complete": false,
            "reasons": [{"kind": "incomplete-index", "detail": format!("the index's last build or sync did not finish in {}, and a sync is finishing it", tmp.path.display())}]
        }));
        assert!(value.get("reasons").is_none());
    }

    #[test]
    fn base_sync_suppresses_up_to_date_only_for_active_jobs() {
        use QueuePlace::*;
        let index = indexed();
        for (place, line, current) in [
            (Queued { jobs_ahead: 4, cold_builds_ahead: 0 }, "Index sync: queued, 4 jobs ahead", false),
            (Running, "Index sync: running", false),
            (NotQueued, "Index is up to date", true),
        ] {
            let text = answer_with_state(&index.path, &[], None, None, Some(place), false);
            assert_eq!(text.exit_code, 0);
            assert!(text.stdout.contains(line), "{}", text.stdout);
            assert_eq!(text.stdout.contains("Index is up to date"), current);
        }
    }

    #[test]
    fn zit_status_is_answered_from_the_index_root() {
        let dir = indexed();
        let root = dir.path.display().to_string();

        let text = answer(&dir.path, &[]);
        assert_eq!((text.exit_code, text.stderr.as_str()), (0, ""), "{text:?}");
        assert!(text.stdout.starts_with("\nTing Status\n\n"), "{text:?}");
        assert!(text.stdout.contains(&format!("Project: {root}\n")), "{text:?}");
        assert!(text.stdout.contains("Nodes by Kind:"), "{text:?}");

        let json = answer(&dir.path, &["-j"]);
        assert_eq!((json.exit_code, json.stderr.as_str()), (0, ""), "{json:?}");
        assert_eq!(json.stdout.lines().count(), 1, "{json:?}");
        let value: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(
            (&value["initialized"], &value["projectPath"], &value["fileCount"]),
            (&serde_json::json!(true), &serde_json::json!(root), &serde_json::json!(1)),
            "{value}"
        );
        assert!(!value["version"].as_str().unwrap().is_empty(), "{value}");
        assert_eq!(value["indexState"][0]["folder"], serde_json::json!(root), "{value}");
        assert_eq!(value["indexState"].as_array().map(Vec::len), Some(1), "{value}");
        let state = &value["indexState"][0];
        let revision = state["revision"].as_str().unwrap_or("no revision");
        let index_line = format!("Index: {revision} write {}", state["writes"]);
        assert_eq!(text.stdout.lines().last(), Some(index_line.as_str()), "{text:?}");

        let empty = TempDir::new("status-cli-command-empty");
        let missing = answer(&empty.path, &[]);
        assert_eq!((missing.exit_code, missing.stdout.as_str()), (1, ""), "{missing:?}");
        assert!(
            opens_no_database(&missing.stderr),
            "{missing:?}"
        );
    }

    #[test]
    fn zit_status_reads_the_index_in_the_requests_data_folder() {
        let dir = TempDir::new("status-cli-command-folder");
        index_at(&dir, &database_path_in(&dir.path, Some(".custom")));
        let root = dir.path.display().to_string();

        let json = answer_in(&dir.path, &["-j"], Some(".custom"));
        assert_eq!((json.exit_code, json.stderr.as_str()), (0, ""), "{json:?}");
        let value: serde_json::Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(
            (&value["indexPath"], &value["fileCount"]),
            (&serde_json::json!(format!("{root}/.custom")), &serde_json::json!(1)),
            "{value}"
        );

        let own = answer_in(&dir.path, &["-j"], None);
        assert_eq!((own.exit_code, own.stdout.as_str()), (1, ""), "{own:?}");
        assert!(opens_no_database(&own.stderr), "{own:?}");
    }
}
