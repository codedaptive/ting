// codechi:test rit
use super::session_builder_support_tests::{assert_no_data_dir_env, ensures, fresh, marker, marker_in};
use super::Session;
use crate::builder::test_builder::RecordingBuilder;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest, ToolRegistry};
use ::shared::test_repo::TempDir;
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// One hold the builder was asked for: (project path, anchor root, folder key).
type Hold = (PathBuf, PathBuf, Option<String>);

/// Records every `ensure_in` with its folder key; `ensure` is `ensure_in` in the server's own folder (None).
#[derive(Default)]
struct FolderRecorder {
    holds: Mutex<Vec<Hold>>,
}

impl ProjectBuilder for FolderRecorder {
    fn ensure(&self, project_path: &Path, anchor_root: &Path) -> ProjectEnsureOutcome {
        self.ensure_in(project_path, anchor_root, None)
    }

    fn ensure_in(&self, project_path: &Path, anchor_root: &Path, folder: Option<&str>) -> ProjectEnsureOutcome {
        let hold = (project_path.to_path_buf(), anchor_root.to_path_buf(), folder.map(str::to_string));
        self.holds.lock().unwrap().push(hold);
        ProjectEnsureOutcome::default()
    }

    fn release(&self, _root: &Path) {}

    fn stop(&self) {}
}

/// A hold of `root` anchored at itself, in the folder `folder` keys.
fn held(root: &Path, folder: Option<&str>) -> Hold {
    (root.to_path_buf(), root.to_path_buf(), folder.map(str::to_string))
}

#[test]
fn cli_command_readiness_follows_answer_kind() {
    use super::CallReadiness;
    use ::server_core::protocol::AnswerKind;

    struct Probe(AnswerKind);
    impl CliCommand for Probe {
        fn answer(&self, _: &CliCommandCall<'_>) -> CliCommandAnswer {
            CliCommandAnswer { stdout: "x".into(), kind: self.0, ..Default::default() }
        }
    }

    assert_no_data_dir_env();
    let index = TempDir::new("cli-command-kind");
    marker(&index.path);
    let params = json!({"command": "callers", "args": [], "launchDir": index.path, "start": index.path});
    for (kind, expected) in [
        (AnswerKind::Answer, CallReadiness::Ready),
        (AnswerKind::StaleLayerGuidance, CallReadiness::CatchingUp(index.path.clone())),
    ] {
        let mut registry = ToolRegistry::new();
        registry.register_cli_command("callers", Box::new(Probe(kind)));
        let session = Session::new(None, &[], registry).with_control_client(true);
        let mut readiness = CallReadiness::Ready;
        session.cli_command(Some(&params), std::time::Instant::now(), &mut readiness, &json!("cliCommand")).unwrap();
        assert_eq!(readiness, expected, "{kind:?}");
    }
}

struct RequestProbe {
    calls: Arc<AtomicUsize>,
    own_index: bool,
    own_root: Option<PathBuf>,
}

impl CliCommand for RequestProbe {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let request = call.request;
        CliCommandAnswer {
            stdout: if request.args == ["probeSavings"] {
                json!(call.savings.as_ref().map(|s| (&s.session, s.line))).to_string()
            } else {
                format!("{} {:?} {}\n", request.command, request.args, call.index_root.display())
            },
            stderr: format!("fresh sync: {}\n", call.fresh_sync.is_some()),
            exit_code: 3,
            ..Default::default()
        }
    }

    fn picks_its_own_index(&self) -> bool {
        self.own_index
    }

    fn own_index_root(&self, _request: &CliCommandRequest, _projects: &Arc<OpenProjects>) -> Option<PathBuf> {
        self.own_root.clone()
    }
}

fn session(control: bool) -> (Session, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut registry = ToolRegistry::new();
    registry.register_cli_command("callers", Box::new(RequestProbe { calls: calls.clone(), own_index: false, own_root: None }));
    let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None));
    (Session::shared(None, &[], Arc::new(engine)).with_control_client(control), calls)
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 9, "method": "ccting/cliCommand", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

fn register_stale_overlay(root: &Path, state: &Path) {
    ::builder::registry::register_project(
        state,
        root,
        &::builder::registry::RegisterOptions {
            base: Some(root.join("missing-base").to_string_lossy().into_owned()),
            kind: Some(::builder::registry::ProjectKind::Overlay),
            ..Default::default()
        },
    ).unwrap();
}

pub(super) fn flat_index_with_stale_overlay(root: &Path, state: &Path) {
    register_stale_overlay(root, state);
    marker(root);
}

pub(super) fn layered_index_with_stale_overlay(root: &Path, state: &Path) {
    use ::builder::{BuilderRequest, BuilderService, BuilderToServer};
    use ::shared::test_repo::git;

    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    git(root, &["checkout", "-q", "-b", "b1"]);
    git(root, &["config", "branch.b1.ccvcslibparent", "main"]);
    std::fs::write(root.join("child.rs"), "pub fn child() {}\n").unwrap();
    git(root, &["add", "child.rs"]);
    git(root, &["commit", "-q", "-m", "child"]);
    let mut options = ::builder_process::BuilderProcessOptions::new(state).service;
    options.home = Some(state.to_path_buf());
    let watch_options = options.watch_options;
    options.watch_options = Arc::new(move || {
        let mut options = watch_options();
        options.watch.probe.env = Some([("CCTING_NO_WATCH".into(), "1".into())].into());
        options
    });
    options.send = Arc::new(|message| {
        if let BuilderToServer::Reply(reply) = message {
            assert!(reply.ok, "{reply:?}");
        }
    });
    let builder = BuilderService::start(options).unwrap();
    builder.handle(BuilderRequest::Init { id: 1, root: root.to_str().unwrap().into(), folder: None });
    builder.stop(std::time::Duration::from_secs(60));
    register_stale_overlay(root, state);
    assert_eq!(::server_core::anchor::own_layer_built_in(state, root, None), Some(true));
}

fn owned_files(root: &Path) -> Arc<dyn ::shared::FileSource> {
    use ::source_files::DiskFileSource;

    let vcs = Arc::new(::repo_state::GitVcs::default());
    assert!(matches!(::repo_state::has_no_chain(&*vcs, root), Ok(false)), "{}", root.display());
    let git = vcs.clone();
    let commit_root = root.to_path_buf();
    let commit = Arc::new(
        move |head: Option<&::repo_state::Revision>, read: &mut dyn FnMut(&dyn ::shared::FileSource)| {
            read(&::shared::RevisionFileSource::new(
                &*git,
                &commit_root,
                head,
                Some(::shared::HeldPaths { source: &DiskFileSource, is_held: &|_: &str| false }),
            ));
        },
    );
    Arc::new(::repo_state::OwnedLayerFileSource::new(vcs, root.to_path_buf(), Arc::new(DiskFileSource), commit))
}

pub(super) fn layered_engine(registry: ToolRegistry, state: &Path) -> Engine {
    let opened = state.to_path_buf();
    let projects = OpenProjects::new(Arc::new(move |root| {
        let own = ::builder::open_own_view_with_root_graph(&opened, root, None)
            .ok_or_else(|| "missing own layer".to_string())?
            .map_err(|error| error.to_string())?;
        ::tool_support::project::open_indexed_project_over_own_layer(
            root,
            own.view,
            own.root_graph,
            &own.root_graph_file,
            owned_files(root),
        )
    }), None);
    let mut engine = Engine::new(registry, projects)
        .with_builder(Arc::new(RecordingBuilder::default()))
        .with_vcs_root(Arc::new(|path| ::shared::git::working_copy_root(&::shared::git::default_vcs(), path)));
    engine.state_dir = Some(state.to_path_buf());
    engine
}

mod without_builder {
    use super::*;
    use ::builder::{BuildAnswer, BuilderFreshness, InitAnswer, PathsSync, SyncAnswer};
    use ::server_core::protocol::{LayerState, QueuePlace};
    use ::watch_sync::WatchSyncError;
    use std::sync::mpsc;
    use std::time::Duration;

    type Reply<T> = Option<Result<T, WatchSyncError>>;

    struct Blocked {
        late: bool,
        state: Option<LayerState>,
        place: Option<QueuePlace>,
        calls: AtomicUsize,
        gate: Mutex<mpsc::Receiver<()>>,
    }

    impl Blocked {
        fn wait<T>(&self) -> T {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let _ = self.gate.lock().unwrap().recv();
            panic!("unexpected builder call")
        }
    }

    impl ProjectBuilder for Blocked {
        fn queue_place_in(&self, _: &Path, _: Option<&str>, _ask: bool) -> Option<QueuePlace> {
            if self.late {
                let _ = self.gate.lock().unwrap().recv();
            }
            self.place.clone()
        }
        fn layer_state_in(&self, _: &Path, _: Option<&str>, _ask: bool) -> Option<LayerState> {
            if self.late {
                let _ = self.gate.lock().unwrap().recv();
            }
            self.state.clone()
        }
        fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { self.wait() }
        fn ensure_in(&self, _: &Path, _: &Path, _: Option<&str>) -> ProjectEnsureOutcome { self.wait() }
        fn freshness(&self, _: &Path) -> Option<BuilderFreshness> { self.wait() }
        fn freshness_in(&self, _: &Path, _: Option<&str>) -> Option<BuilderFreshness> { self.wait() }
        fn sync(&self, _: &Path) -> Reply<SyncAnswer> { self.wait() }
        fn sync_in(&self, _: &Path, _: Option<&str>) -> Reply<SyncAnswer> { self.wait() }
        fn sync_paths(&self, _: &Path, _: &[String]) -> Reply<PathsSync> { self.wait() }
        fn sync_paths_in(&self, _: &Path, _: &[String], _: Option<&str>) -> Reply<PathsSync> { self.wait() }
        fn init(&self, _: &Path, _: Option<&str>) -> Reply<InitAnswer> { self.wait() }
        fn index(&self, _: &Path, _: Option<&str>, _: bool) -> Reply<BuildAnswer> { self.wait() }
        fn remove_index(&self, _: &Path, _: Option<&str>) -> Reply<::builder::IndexRemoval> { self.wait() }
        fn catch_up_start(&self, _: &Path, _: Option<&str>) -> Reply<()> { self.wait() }
        fn release(&self, _: &Path) { self.wait() }
        fn release_in(&self, _: &Path, _: Option<&str>) { self.wait() }
        fn stop(&self) { self.wait() }
    }

    struct Probe;

    impl CliCommand for Probe {
        fn answers_without_builder(&self) -> bool { true }

        fn asks_for_json(&self, request: &CliCommandRequest) -> bool { request.args == ["-fjson"] }

        fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
            CliCommandAnswer {
                stdout: format!(
                    "{} {:?} {:?} {:?}",
                    call.index_root.display(), call.layer_state, call.queue_place, call.not_read_in_time
                ),
                stderr: String::new(),
                exit_code: 0,
                ..Default::default()
            }
        }
    }

    #[test]
    fn zut_status_skips_builder_jobs_and_reports_failed_first_builds() {
        let index = TempDir::new("status-index");
        marker(&index.path);
        let state_dir = TempDir::new("status-state");
        let failed = Some(LayerState::Failed { message: "boom".into() });
        for (state, late, place, expected) in [
            (None, false, QueuePlace::Running, "None Some(Running) []"),
            (failed, false, QueuePlace::NotQueued, "Some(Failed { message: \"boom\" }) Some(NotQueued) []"),
            (None, true, QueuePlace::Running, r#"None None ["layerBuild", "indexSync", "lineage"]"#),
        ] {
            let (_keep, gate) = mpsc::channel();
            let builder = Arc::new(Blocked { late, state, place: Some(place), calls: AtomicUsize::new(0), gate: Mutex::new(gate) });
            let hook = builder.clone();
            let projects = OpenProjects::new(open_fake_project(), None).with_open_hook(Arc::new(move |_, _| hook.wait()));
            let mut registry = ToolRegistry::new();
            registry.register_cli_command("status", Box::new(Probe));
            let (_keep_lineage, lineage_gate) = mpsc::channel::<()>();
            let lineage_gate = Mutex::new(lineage_gate);
            let mut engine = Engine::new(registry, projects).with_builder(builder.clone()).with_lineage_check(Arc::new(move |_| {
                if late {
                    let _ = lineage_gate.lock().unwrap().recv();
                }
                None
            }));
            engine.state_dir = Some(state_dir.path.clone());
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            let mut params = json!({"command":"status", "args":[], "start":index.path, "launchDir":index.path, "startIsRoot":true});
            if late {
                params["env"] = json!({"CCTING_STATUS_DEADLINE_MS": "0"});
            }
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                tx.send(session.cli_command(
                    Some(&params),
                    std::time::Instant::now(),
                    &mut crate::protocol::CallReadiness::Ready,
                    &json!("cliCommand"),
                )).unwrap();
            });
            let result = rx.recv_timeout(Duration::from_secs(1)).expect("status waited on the builder").unwrap();
            assert_eq!(builder.calls.load(Ordering::SeqCst), 0);
            assert_eq!(result["stdout"], format!("{} {expected}", index.path.display()));
            assert_eq!(result["exitCode"], 0, "{expected}");
        }
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_cli_command_layered_index_ignores_stale_overlay_record() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-command-layered-overlay");
        let state = TempDir::new("cli-command-layered-state");
        layered_index_with_stale_overlay(&index.path, &state.path);
        let calls = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register_cli_command("callers", Box::new(RequestProbe { calls: calls.clone(), own_index: false, own_root: None }));
        let engine = layered_engine(registry, &state.path);
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let params = json!({"command": "callers", "args": [], "launchDir": index.path, "start": index.path});
        let mut readiness = super::super::CallReadiness::Ready;
        let answer = session.cli_command(Some(&params), std::time::Instant::now(), &mut readiness, &json!("cliCommand")).unwrap();
        assert_eq!(answer["stdout"], format!("callers [] {}\n", index.path.display()));
        assert_eq!(readiness, super::super::CallReadiness::Ready);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn zit_cli_command_no_wait_layered_index_ignores_stale_overlay_record() {
        struct StatusProbe;
        impl CliCommand for StatusProbe {
            fn answers_without_builder(&self) -> bool { true }
            fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
                CliCommandAnswer { stdout: format!("{:?}", call.layer_state), ..Default::default() }
            }
        }

        assert_no_data_dir_env();
        let index = TempDir::new("cli-status-layered-overlay");
        let state = TempDir::new("cli-status-layered-state");
        layered_index_with_stale_overlay(&index.path, &state.path);
        let mut registry = ToolRegistry::new();
        registry.register_cli_command("status", Box::new(StatusProbe));
        let engine = layered_engine(registry, &state.path);
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let params = json!({"command": "status", "args": [], "launchDir": index.path, "start": index.path});
        let mut readiness = super::super::CallReadiness::Ready;
        let answer = session.cli_command(Some(&params), std::time::Instant::now(), &mut readiness, &json!("cliCommand")).unwrap();
        assert_eq!(answer["stdout"], "Some(Built)");
        assert_eq!(readiness, super::super::CallReadiness::Ready);
    }

    #[test]
    fn zit_cli_command_flat_index_ignores_stale_overlay_record() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-command-flat-overlay");
        let state = TempDir::new("cli-command-flat-state");
        flat_index_with_stale_overlay(&index.path, &state.path);
        let calls = Arc::new(AtomicUsize::new(0));
        let mut registry = ToolRegistry::new();
        registry.register_cli_command("callers", Box::new(RequestProbe { calls: calls.clone(), own_index: false, own_root: None }));
        let projects = OpenProjects::new(Arc::new(::tool_support::project::open_indexed_project), None);
        let mut engine = Engine::new(registry, projects).with_builder(Arc::new(RecordingBuilder::default()));
        engine.state_dir = Some(state.path.clone());
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let params = json!({"command": "callers", "args": [], "launchDir": index.path, "start": index.path});
        let mut readiness = super::super::CallReadiness::Ready;
        let answer = session.cli_command(Some(&params), std::time::Instant::now(), &mut readiness, &json!("cliCommand")).unwrap();
        assert_eq!(answer["stdout"], format!("callers [] {}\n", index.path.display()));
        assert_eq!(readiness, super::super::CallReadiness::Ready);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn zit_cli_command_over_the_ceiling_answers_the_lineage_guidance_without_the_builder() {
        struct Guided(bool);
        impl CliCommand for Guided {
            fn answer(&self, _: &CliCommandCall<'_>) -> CliCommandAnswer {
                panic!("answered a folder over the ceiling")
            }
            fn answers_without_builder(&self) -> bool { self.0 }
            fn exits_zero_with_guidance(&self) -> bool { self.0 }
        }

        let start = Path::new("/work/topic");
        let guidance = ::server_core::protocol::lineage_guidance(start, 9);
        let text = format!("{guidance}\n");
        for (case, status, args, stdout, exit_code) in [
            ("command", false, json!([]), text.clone(), 1),
            ("command --json", false, json!(["--json"]), format!("{}\n", json!({"message": guidance})), 1),
            ("status", true, json!([]), text, 0),
        ] {
            let builder = Arc::new(RecordingBuilder::default());
            let mut registry = ToolRegistry::new();
            registry.register_cli_command("callers", Box::new(Guided(status)));
            let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None))
                .with_builder(builder.clone())
                .with_lineage_check(Arc::new(|_| Some(9)));
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            let params = json!({"command": "callers", "args": args, "launchDir": start, "start": start});
            assert_eq!(reply(&session, params)["result"], json!({"stdout": stdout, "stderr": "", "exitCode": exit_code}), "{case}");
            assert_eq!(builder.asked(), Vec::<String>::new(), "{case}");
            assert!(builder.queue_reads.lock().unwrap().is_empty(), "{case}");
        }
    }

    #[test]
    fn zit_cli_command() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-command-index");
        marker(&index.path);
        let bare = TempDir::new("cli-command-bare");
        let root = index.path.to_str().unwrap();
        let request = |command: &str, start: &str| {
            json!({"command": command, "args": ["main"], "launchDir": "/launch", "start": start})
        };

        let (refused, calls) = session(false);
        assert_eq!(
            reply(&refused, request("callers", root))["error"],
            json!({"code": -32600, "message": "ccting/cliCommand is only for the ccting CLI"})
        );

        let (control, control_calls) = session(true);
        let bare_root = bare.path.to_str().unwrap();
        let rows = [
            ("no launchDir", json!({"command": "callers", "args": [], "start": root}), "Missing launchDir"),
            ("relative start", json!({"command": "callers", "args": [], "launchDir": "/l", "start": "r"}),
                "The start must be an absolute path: r"),
            ("unknown command", request("nope", root), "Unknown CLI command: nope"),
        ];
        for (case, params, message) in rows {
            assert_eq!(reply(&control, params)["error"], json!({"code": -32602, "message": message}), "{case}");
        }
        let no_args = json!({"command": "callers", "launchDir": "/l", "start": root});
        let invalid = reply(&control, no_args)["error"]["message"].as_str().unwrap().to_string();
        assert!(invalid.starts_with("Invalid params: "), "{invalid}");
        assert_eq!(
            reply(&control, request("callers", bare_root))["error"],
            json!({"code": -32602, "message": format!("Ting not initialized in {bare_root}"),
                   "data": {"errorName": "notInitialized"}})
        );
        assert_eq!(control_calls.load(Ordering::SeqCst) + calls.load(Ordering::SeqCst), 0);

        assert_eq!(
            reply(&control, request("callers", root))["result"],
            json!({"stdout": format!("callers [\"main\"] {root}\n"), "stderr": "fresh sync: false\n", "exitCode": 3})
        );
        assert_eq!(control_calls.load(Ordering::SeqCst), 1);
        for (env, want) in [(json!({"CODETEAM_SESSION":"team"}), json!(["team", true])), (json!({}), json!(["", false]))] {
            let params = json!({"command":"callers", "args":["probeSavings"], "launchDir":"/launch", "start":root, "env":env});
            assert_eq!(reply(&control, params)["result"]["stdout"], want.to_string());
        }
    }

    /// The server picks the root from `start`: the nearest initialized index at or above it, past a folder whose
    /// own index file holds no index (0 bytes); with `startIsRoot`, `start` itself or not initialized.
    #[test]
    fn zit_cli_command_picks_the_root_from_its_start() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-command-walk");
        marker(&index.path);
        let sub = index.path.join("sub");
        std::fs::create_dir_all(sub.join(DEFAULT_INDEX_DIR)).unwrap();
        std::fs::write(sub.join(DEFAULT_INDEX_DIR).join(DATABASE_FILENAME), "").unwrap();
        let (root, sub_path) = (index.path.to_str().unwrap(), sub.to_str().unwrap());
        let (control, _) = session(true);
        let not_initialized = json!({"code": -32602, "message": format!("Ting not initialized in {sub_path}"),
                                     "data": {"errorName": "notInitialized"}});
        let rows = [
            ("walk from sub", sub_path, false, Some(root)),
            ("root itself", root, true, Some(root)),
            ("sub as the root", sub_path, true, None),
        ];
        for (case, start, start_is_root, picked) in rows {
            let params = json!({"command": "callers", "args": [], "launchDir": "/l", "start": start,
                                "startIsRoot": start_is_root});
            let answer = reply(&control, params);
            match picked {
                Some(picked) => assert_eq!(answer["result"]["stdout"], json!(format!("callers [] {picked}\n")), "{case}"),
                None => assert_eq!(answer["error"], not_initialized, "{case}"),
            }
        }
    }

    /// With a builder, the picked root is ensured once, anchored by its own anchor, before the command answers; a
    /// root already open and held, with no rebuild fence, is not asked again.
    #[test]
    fn zit_cli_command_has_the_builder_hold_the_picked_root() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-command-ensure");
        marker(&index.path);
        let root = index.path.to_str().unwrap();
        let params = json!({"command": "callers", "args": [], "launchDir": "/launch", "start": root});
        // (case, root already open and held, ensures asked)
        let rows = [
            ("first open", false, vec![format!("ensure {root} {root}")]),
            ("already open and held", true, Vec::new()),
        ];
        for (case, held, expected_ensures) in rows {
            let builder = Arc::new(RecordingBuilder::default());
            let mut registry = ToolRegistry::new();
            registry.register_cli_command("callers", Box::new(RequestProbe { calls: Arc::new(AtomicUsize::new(0)), own_index: false, own_root: None }));
            let projects = OpenProjects::new(open_fake_project(), None);
            let engine = Engine::new(registry, projects).with_builder(builder.clone());
            if held {
                drop(engine.projects.open(&index.path).unwrap());
                *builder.fresh.lock().unwrap() = Some(fresh(&index.path));
            }
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            assert_eq!(
                reply(&session, params.clone())["result"],
                json!({"stdout": format!("callers [] {root}\n"), "stderr": "fresh sync: true\n", "exitCode": 3}),
                "{case}"
            );
            assert_eq!(ensures(&builder), expected_ensures, "{case}");
        }
    }

    /// A command that picks its own index is never answered `NOT_INITIALIZED`. The root it picks, indexed or a
    /// plain folder, is the command's root, held once under its own anchor in the request's folder (keyed None in
    /// the server's own, `.custom` in that folder). When it picks none, the builder is asked for no hold and the
    /// command's root is its start. Either way the command gets a fresh-sync handle, whatever the folder.
    #[test]
    fn zit_cli_command_that_picks_its_own_index_is_given_its_root() {
        assert_no_data_dir_env();
        let start = TempDir::new("cli-command-own-start");
        let indexed = TempDir::new("cli-command-own-indexed");
        marker(&indexed.path);
        let plain = TempDir::new("cli-command-own-plain");
        let start_path = start.path.to_str().unwrap();
        let (indexed_path, plain_path) = (indexed.path.to_str().unwrap(), plain.path.to_str().unwrap());
        // (case, the root the command picks, the request's folder, the root it is given, fresh-sync handle, holds)
        let rows = [
            ("indexed root", Some(&indexed.path), None, indexed_path, true, vec![held(&indexed.path, None)]),
            ("indexed root, folder .custom", Some(&indexed.path), Some(".custom"), indexed_path, true,
                vec![held(&indexed.path, Some(".custom"))]),
            ("plain folder root", Some(&plain.path), None, plain_path, true, vec![held(&plain.path, None)]),
            ("no root", None, None, start_path, true, Vec::new()),
            ("no root, folder .custom", None, Some(".custom"), start_path, true, Vec::new()),
        ];
        for (case, own_root, folder, given, fresh_sync, expected_holds) in rows {
            let builder = Arc::new(FolderRecorder::default());
            let calls = Arc::new(AtomicUsize::new(0));
            let probe = RequestProbe { calls: calls.clone(), own_index: true, own_root: own_root.cloned() };
            let mut registry = ToolRegistry::new();
            registry.register_cli_command("prompt-hook", Box::new(probe));
            let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            let params =
                json!({"command": "prompt-hook", "args": [], "launchDir": "/launch", "start": start_path, "folder": folder});
            assert_eq!(
                reply(&session, params)["result"],
                json!({"stdout": format!("prompt-hook [] {given}\n"), "stderr": format!("fresh sync: {fresh_sync}\n"),
                       "exitCode": 3}),
                "{case}"
            );
            assert_eq!(calls.load(Ordering::SeqCst), 1, "{case}");
            assert_eq!(*builder.holds.lock().unwrap(), expected_holds, "{case}");
        }
    }

    /// A request naming a data folder picks the nearest root whose index is in that folder, past a `.ccting`
    /// index nearer its start; that root is held under its own anchor in that folder (keyed `.custom`) and the
    /// command gets a fresh-sync handle. Without a folder, the `.ccting` index is picked and held in the server's
    /// own folder (keyed None).
    #[test]
    fn zit_cli_command_picks_the_root_in_the_requests_folder() {
        assert_no_data_dir_env();
        let index = TempDir::new("cli-command-folder");
        marker_in(&index.path, ".custom");
        let sub = index.path.join("sub");
        marker(&sub);
        let (root, sub_path) = (index.path.to_str().unwrap(), sub.to_str().unwrap());
        // (case, folder, root given, fresh-sync handle, holds asked)
        let rows = [
            ("folder .custom", Some(".custom"), root, true, vec![held(&index.path, Some(".custom"))]),
            ("no folder", None, sub_path, true, vec![held(&sub, None)]),
        ];
        for (case, folder, given, fresh_sync, expected_holds) in rows {
            let builder = Arc::new(FolderRecorder::default());
            let mut registry = ToolRegistry::new();
            registry.register_cli_command("callers", Box::new(RequestProbe { calls: Arc::new(AtomicUsize::new(0)), own_index: false, own_root: None }));
            let engine = Engine::new(registry, OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            let params = json!({"command": "callers", "args": [], "launchDir": "/launch", "start": sub_path, "folder": folder});
            assert_eq!(
                reply(&session, params)["result"],
                json!({"stdout": format!("callers [] {given}\n"), "stderr": format!("fresh sync: {fresh_sync}\n"), "exitCode": 3}),
                "{case}"
            );
            assert_eq!(*builder.holds.lock().unwrap(), expected_holds, "{case}");
        }
    }
}
