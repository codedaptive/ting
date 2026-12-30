// codechi:test rit
use super::session_builder_support_tests::assert_no_data_dir_env;
use super::Session;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use ::builder::{BuildAnswer, BuildProgress, InitAnswer, SyncAnswer};
use crate::engine::Engine;
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::{QueuePlace, ToolRegistry};
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::Duration;

#[derive(Default)]
struct FakeBuilder {
    answer: Option<Result<SyncAnswer, WatchSyncError>>,
    ensure_answer: ProjectEnsureOutcome,
    queue_place: Option<QueuePlace>,
    queue_asks: Mutex<Vec<bool>>,
    roots: Mutex<Vec<PathBuf>>,
    asked_in: Mutex<Vec<(&'static str, PathBuf, Option<String>)>>,
    write_error: Option<WatchSyncError>,
    removal: Option<::builder::IndexRemoval>,
    writes: Mutex<Vec<(&'static str, PathBuf, Option<String>, bool)>>,
    projects: OnceLock<Arc<OpenProjects>>,
    probe: Mutex<Option<JoinHandle<()>>>,
    events: Arc<Mutex<Vec<&'static str>>>,
    observe_removal: bool,
    removal_state: Mutex<Option<(bool, bool)>>,
}

/// How long a probing write lets its open run before it answers. Only an open the server failed to hold back can
/// finish in it; when the server holds it back, the order is the same however long or short this is.
const PROBE_WINDOW: Duration = Duration::from_millis(50);

/// The `extraction` of the sync row below, as a build answer on the wire.
fn build_json() -> Value {
    json!({
        "success": true, "cancelled": false, "filesDiscovered": 1, "filesIndexed": 1, "filesUnsupported": 0,
        "filesSkipped": 0, "filesErrored": 0, "nodesCreated": 2, "edgesCreated": 1, "referencesStored": 0,
        "errors": [], "resolutionError": null, "totalMs": 1.5, "warnings": []
    })
}

impl FakeBuilder {
    fn write<T>(&self, method: &'static str, root: &Path, folder: Option<&str>, quiet: bool, ok: T) -> Option<Result<T, WatchSyncError>> {
        self.writes.lock().unwrap().push((method, root.to_owned(), folder.map(str::to_string), quiet));
        if let Some(projects) = self.projects.get().filter(|_| !self.observe_removal).cloned() {
            let (root, events) = (root.to_owned(), self.events.clone());
            *self.probe.lock().unwrap() = Some(std::thread::spawn(move || {
                drop(projects.open_in(&root, None).unwrap());
                events.lock().unwrap().push("opened");
            }));
            std::thread::sleep(PROBE_WINDOW);
            self.events.lock().unwrap().push("builder answered");
        }
        Some(self.write_error.clone().map_or(Ok(ok), Err))
    }
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { self.ensure_answer.clone() }
    fn queue_place_in(&self, _: &Path, _: Option<&str>, ask: bool) -> Option<QueuePlace> {
        self.queue_asks.lock().unwrap().push(ask);
        self.queue_place.clone()
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn sync(&self, root: &Path) -> Option<Result<SyncAnswer, WatchSyncError>> {
        self.roots.lock().unwrap().push(root.to_owned());
        self.answer.clone()
    }
    fn sync_in(&self, root: &Path, folder: Option<&str>) -> Option<Result<SyncAnswer, WatchSyncError>> {
        self.asked_in.lock().unwrap().push(("sync_in", root.to_owned(), folder.map(str::to_string)));
        self.sync(root)
    }
    fn init(&self, root: &Path, folder: Option<&str>) -> Option<Result<InitAnswer, WatchSyncError>> {
        self.write("init", root, folder, false, InitAnswer::AlreadyInitialized { root: "/r".into() })
    }
    fn index(&self, root: &Path, folder: Option<&str>, quiet: bool) -> Option<Result<BuildAnswer, WatchSyncError>> {
        self.write("index", root, folder, quiet, serde_json::from_value(build_json()).unwrap())
    }
    fn remove_index(&self, root: &Path, folder: Option<&str>) -> Option<Result<::builder::IndexRemoval, WatchSyncError>> {
        if self.observe_removal {
            let projects = self.projects.get().unwrap();
            *self.removal_state.lock().unwrap() = Some((
                projects.roots().iter().any(|open| open == root),
                projects.is_fenced_in(root, folder),
            ));
        }
        self.write("remove_index", root, folder, false, self.removal.clone().unwrap_or_else(|| ::builder::IndexRemoval {
            removed: true, kept: vec![], unlinked: vec![],
        }))
    }
}

/// A builder that answers `NotHeld` for a root until `ensure` has been asked for it; then, when `holds`, `sync`.
struct HoldingBuilder {
    holds: bool,
    sync: SyncAnswer,
    ensured: Mutex<Vec<(PathBuf, PathBuf)>>,
}

impl ProjectBuilder for HoldingBuilder {
    fn ensure(&self, root: &Path, anchor: &Path) -> ProjectEnsureOutcome {
        self.ensured.lock().unwrap().push((root.to_owned(), anchor.to_owned()));
        ProjectEnsureOutcome::None { unbuilt: None }
    }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn sync(&self, root: &Path) -> Option<Result<SyncAnswer, WatchSyncError>> {
        let ensured = self.ensured.lock().unwrap().iter().any(|(held, _)| held == root);
        Some(if self.holds && ensured { Ok(self.sync.clone()) } else { Err(WatchSyncError::NotHeld("not held".into())) })
    }
}

/// A builder whose `init_with_progress` and `index_with_progress` hand `progress` the two `PROGRESS` reports, then
/// answer as `FakeBuilder` does.
pub(super) struct ProgressBuilder;

/// The reports `ProgressBuilder` hands on, as `BuildProgress` reads them off the wire.
const PROGRESS: [&str; 2] = [
    r#"{"phase":"scanning","current":1,"total":0,"currentFile":"a.py"}"#,
    r#"{"phase":"parsing","current":1,"total":2}"#,
];

/// The `ccting/indexWriteEvent` lines `PROGRESS` is sent as, written out by hand.
pub(super) const PROGRESS_LINES: [&str; 2] = [
    r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"scanning","current":1,"total":0,"currentFile":"a.py"}}}}"#,
    r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"parsing","current":1,"total":2}}}}"#,
];

fn report(progress: &mut dyn FnMut(&BuildProgress)) {
    PROGRESS.iter().for_each(|line| progress(&serde_json::from_str(line).unwrap()));
}

impl ProjectBuilder for ProgressBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::None { unbuilt: None } }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn init_with_progress(&self, _: &Path, _: Option<&str>, progress: &mut dyn FnMut(&BuildProgress)) -> Option<Result<InitAnswer, WatchSyncError>> {
        report(progress);
        Some(Ok(InitAnswer::AlreadyInitialized { root: "/r".into() }))
    }
    fn index_with_progress(&self, _: &Path, _: Option<&str>, _: bool, progress: &mut dyn FnMut(&BuildProgress)) -> Option<Result<BuildAnswer, WatchSyncError>> {
        report(progress);
        Some(Ok(serde_json::from_value(build_json()).unwrap()))
    }
}

/// A control session over an engine whose builder is `builder`.
pub(super) fn builder_session(builder: Arc<dyn ProjectBuilder>) -> Session {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder);
    Session::shared(None, &[], Arc::new(engine)).with_control_client(true)
}

fn session(builder: Option<Arc<FakeBuilder>>) -> Session {
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    let engine = match builder { Some(builder) => engine.with_builder(builder), None => engine };
    Session::shared(None, &[], Arc::new(engine)).with_control_client(true)
}

fn builder(answer: Option<Result<SyncAnswer, WatchSyncError>>) -> Arc<FakeBuilder> {
    Arc::new(FakeBuilder { answer, ..Default::default() })
}

const GUIDANCE: &str = "/r has 9 lineage levels; Ting serves a folder with at most 8. Reduce the depth: set the \
    folder's parent nearer the trunk (branch.<branch>.ccvcslibParent), or rebase onto a branch nearer it; or build Ting \
    with a higher shared::LINEAGE_LEVEL_CEILING.";

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc":"2.0","id":3,"method":"ccting/indexWrite","params":params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_connection_without_the_control_hello_is_refused_and_the_builder_is_not_asked() {
        let builder = builder(None);
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
            .with_builder(builder.clone());
        let session = Session::shared(None, &[], Arc::new(engine));
        assert_eq!(
            reply(&session, json!({"root":"/r", "op":"sync"}))["error"],
            json!({"code":-32600,"message":"ccting/indexWrite is only for the ccting CLI"})
        );
        assert!(builder.roots.lock().unwrap().is_empty());
    }

    #[test]
    fn zit_missing_blank_and_non_string_roots_are_invalid() {
        let session = session(None);
        for params in [json!({"op":"sync"}), json!({"op":"sync","root":" "}), json!({"op":"sync","root":5})] {
            assert_eq!(reply(&session, params)["error"], json!({"code":-32602,"message":"Missing root"}));
        }
    }

    #[test]
    fn zit_relative_root_is_invalid() {
        assert_eq!(reply(&session(None), json!({"root":"relative","op":"sync"}))["error"], json!({"code":-32602,"message":"The root must be an absolute path: relative"}));
    }

    #[test]
    fn zit_missing_or_unknown_op_is_invalid() {
        let session = session(None);
        for (params, message) in [(json!({"root":"/r"}), "Unknown op: undefined"), (json!({"root":"/r","op":"bogus"}), "Unknown op: bogus"), (json!({}), "Unknown op: undefined"), (Value::Null, "Unknown op: undefined")] {
            assert_eq!(reply(&session, params)["error"], json!({"code":-32602,"message":message}));
        }
    }

    #[test]
    fn zit_reindex_and_release_do_not_ask_builder() {
        for op in ["reindex", "release"] {
            let builder = builder(None);
            assert_eq!(reply(&session(Some(builder.clone())), json!({"root":"/r","op":op}))["result"], json!({"routed":false,"reason":"this server routes only sync, init, index and uninit"}), "{op}");
            assert!(builder.roots.lock().unwrap().is_empty(), "{op}");
            assert!(builder.writes.lock().unwrap().is_empty(), "{op}");
        }
    }

    #[test]
    fn zit_init_index_and_uninit_route_to_their_builder_method_with_folder_and_quiet_and_reply_with_its_answer() {
        let held = || Some(WatchSyncError::LockUnavailable("held".into()));
        let some = |folder: &str| Some(folder.to_string());
        let kept = || ::builder::KeptIndexEntry {
            path: "/r/.ccting/keep.txt".into(), reason: ::builder::KeptIndexReason::Foreign,
        };
        let rows = [
            ("init in a folder", json!({"root":"/r","op":"init","folder":".cg"}), None, None,
                json!({"result":{"routed":true,"result":{"outcome":"alreadyInitialized","root":"/r"}}}), vec![("init", some(".cg"), false)]),
            ("quiet index in a folder", json!({"root":"/r","op":"index","folder":".cg","quiet":true}), None, None,
                json!({"result":{"routed":true,"result":build_json()}}), vec![("index", some(".cg"), true)]),
            ("index, no folder, not quiet", json!({"root":"/r","op":"index"}), None, None,
                json!({"result":{"routed":true,"result":build_json()}}), vec![("index", None, false)]),
            ("uninit in a folder", json!({"root":"/r","op":"uninit","folder":".cg"}), None, None,
                json!({"result":{"routed":true,"result":{"removed":true,"kept":[]}}}), vec![("remove_index", some(".cg"), false)]),
            ("uninit, null folder", json!({"root":"/r","op":"uninit","folder":null}), None, None,
                json!({"result":{"routed":true,"result":{"removed":true,"kept":[]}}}), vec![("remove_index", None, false)]),
            ("uninit kept", json!({"root":"/r","op":"uninit"}), None,
                Some(::builder::IndexRemoval { removed: false, kept: vec![kept()], unlinked: vec![] }),
                json!({"result":{"routed":true,"result":{"removed":false,"kept":[{"path":"/r/.ccting/keep.txt","reason":"foreign"}]}}}), vec![("remove_index", None, false)]),
            ("uninit kept and unlinked", json!({"root":"/r","op":"uninit"}), None,
                Some(::builder::IndexRemoval { removed: true, kept: vec![kept()], unlinked: vec!["/r/.ccting".into()] }),
                json!({"result":{"routed":true,"result":{"removed":true,"kept":[{"path":"/r/.ccting/keep.txt","reason":"foreign"}],"unlinked":["/r/.ccting"]}}}), vec![("remove_index", None, false)]),
            ("uninit contention", json!({"root":"/r","op":"uninit"}), held(), None,
                json!({"error":{"code":-32603,"message":"held","data":{"errorName":"LockUnavailableError"}}}), vec![("remove_index", None, false)]),
            ("uninit stopping", json!({"root":"/r","op":"uninit"}), Some(WatchSyncError::Failed(::builder::UNINIT_STOPPING_MESSAGE.into())), None,
                json!({"error":{"code":-32603,"message":"the index builder is stopping, nothing was removed, run uninit again","data":{"errorName":"Error"}}}), vec![("remove_index", None, false)]),
            ("uninit held by pid", json!({"root":"/r","op":"uninit"}), Some(WatchSyncError::LockUnavailable("index held by pid 4242 (ccting serve)".into())), None,
                json!({"error":{"code":-32603,"message":"index held by pid 4242 (ccting serve)","data":{"errorName":"LockUnavailableError"}}}), vec![("remove_index", None, false)]),
            ("uninit removal failure", json!({"root":"/r","op":"uninit"}), Some(WatchSyncError::Failed("could not remove the index of /r: /r/.ccting/ccting.db: Permission denied; left: /r/.ccting/ccting.db, /r/.ccting/db.key".into())), None,
                json!({"error":{"code":-32603,"message":"could not remove the index of /r: /r/.ccting/ccting.db: Permission denied; left: /r/.ccting/ccting.db, /r/.ccting/db.key","data":{"errorName":"Error"}}}), vec![("remove_index", None, false)]),
            ("non-string folder", json!({"root":"/r","op":"index","folder":5}), None, None,
                json!({"error":{"code":-32602,"message":"Invalid folder"}}), vec![]),
        ];
        for (case, params, write_error, removal, expected, asked) in rows {
            let builder = Arc::new(FakeBuilder { write_error, removal, ..Default::default() });
            let answer = reply(&session(Some(builder.clone())), params);
            let key = if expected.get("error").is_some() { "error" } else { "result" };
            assert_eq!(json!({key: answer[key]}), expected, "{case}");
            let asked: Vec<_> = asked.into_iter().map(|(method, folder, quiet)| (method, PathBuf::from("/r"), folder, quiet)).collect();
            assert_eq!(*builder.writes.lock().unwrap(), asked, "{case}");
        }
    }

    #[test]
    fn zit_uninit_closes_its_project_and_holds_the_fence_during_removal() {
        let builder = Arc::new(FakeBuilder { observe_removal: true, ..Default::default() });
        let engine = Arc::new(Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone()));
        assert!(builder.projects.set(engine.projects.clone()).is_ok());
        drop(engine.projects.open_in(Path::new("/r"), None).unwrap());
        assert_eq!(engine.projects.roots(), [PathBuf::from("/r")]);
        let session = Session::shared(None, &[], engine).with_control_client(true);
        assert_eq!(reply(&session, json!({"root":"/r","op":"uninit"}))["result"], json!({"routed":true,"result":{"removed":true,"kept":[]}}));
        assert_eq!(*builder.removal_state.lock().unwrap(), Some((false, true)));
    }

    #[test]
    fn zit_init_index_and_uninit_report_first_builds() {
        let queued = json!({"routed":true,"result":{"building":true,"queuePlace":1}});
        let place = QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 0 };
        for (op, queue_place, expected) in [
            ("init", place.clone(), queued.clone()),
            ("index", place.clone(), queued.clone()),
            ("uninit", place, queued),
            ("uninit", QueuePlace::Running, json!({"routed":true,"result":{"building":true}})),
        ] {
            let builder = Arc::new(FakeBuilder {
                write_error: Some(WatchSyncError::NotHeld("queued note text".into())),
                queue_place: Some(queue_place),
                ..Default::default()
            });
            assert_eq!(reply(&session(Some(builder.clone())), json!({"root":"/r","op":op}))["result"], expected, "{op}");
            assert_eq!(*builder.queue_asks.lock().unwrap(), [true]);
        }
    }

    #[test]
    #[ignore = "requires a sleeping concurrent open probe"]
    fn zit_index_and_uninit_open_none_of_the_root_until_the_builder_answers() {
        for op in ["index", "uninit"] {
            let builder = Arc::new(FakeBuilder::default());
            let engine = Arc::new(Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone()));
            assert!(builder.projects.set(engine.projects.clone()).is_ok());
            let session = Session::shared(None, &[], engine).with_control_client(true);
            assert!(reply(&session, json!({"root":"/r","op":op})).get("result").is_some(), "{op}");
            builder.probe.lock().unwrap().take().unwrap().join().unwrap();
            assert_eq!(*builder.events.lock().unwrap(), ["builder answered", "opened"], "{op}");
        }
    }

    #[test]
    fn zit_a_folder_past_the_lineage_ceiling_gets_the_guidance_and_asks_no_builder_except_uninit() {
        let guidance = json!({"lineageGuidance": GUIDANCE});
        let removed = vec![("remove_index", PathBuf::from("/r"), None, false)];
        for (op, expected, writes) in [
            ("init", guidance.clone(), vec![]),
            ("index", guidance.clone(), vec![]),
            ("sync", guidance, vec![]),
            ("uninit", json!({"routed":true,"result":{"removed":true,"kept":[]}}), removed),
        ] {
            let builder = Arc::new(FakeBuilder::default());
            let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
                .with_builder(builder.clone())
                .with_lineage_check(Arc::new(|path| (path == Path::new("/r")).then_some(9)));
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            assert_eq!(reply(&session, json!({"root":"/r","op":op}))["result"], expected, "{op}");
            assert_eq!(*builder.writes.lock().unwrap(), writes, "{op}");
            assert!(builder.asked_in.lock().unwrap().is_empty(), "{op}");
        }
    }

    #[test]
    fn zit_no_builder_is_not_routed() {
        assert_eq!(reply(&session(None), json!({"root":"/r","op":"sync"}))["result"], json!({"routed":false,"reason":"the server has no index builder"}));
    }

    #[test]
    fn zit_sync_uses_requested_root_without_session_anchor() {
        let builder = builder(Some(Err(WatchSyncError::LockUnavailable("Ting writer lock held by another process.".into()))));
        let error = &reply(&session(Some(builder.clone())), json!({"root":"/r","op":"sync"}))["error"];
        assert_eq!((&error["code"], &error["data"]), (&json!(-32603), &json!({"errorName":"LockUnavailableError"})));
        let message = error["message"].as_str().unwrap();
        assert!(message.starts_with("Ting writer lock held by another process."), "{message}");
        assert_eq!(*builder.roots.lock().unwrap(), vec![PathBuf::from("/r")]);
    }

    #[test]
    fn zit_sync_of_a_root_not_held_asks_the_builder_to_hold_it_then_syncs_again() {
        let sync = json!({
            "success": true, "cancelled": false, "filesChecked": 2, "added": ["a.rs"], "modified": [], "removed": [],
            "unchanged": 1, "failed": [], "nodesRemoved": 0, "edgesReattached": 0, "referencesResurrected": 0,
            "extraction": {
                "success": true, "cancelled": false, "filesDiscovered": 1, "filesIndexed": 1, "filesUnsupported": 0,
                "filesSkipped": 0, "filesErrored": 0, "nodesCreated": 2, "edgesCreated": 1, "referencesStored": 0,
                "errors": [], "resolutionError": null, "totalMs": 1.5, "warnings": []
            },
            "warnings": [],
            "notRead": []
        });
        let rows = [
            ("held once asked", true, json!({"routed":true,"result":{"filesChanged":1,"sync":sync.clone()}})),
            ("never held", false, json!({"routed":false,"reason":"not held"})),
        ];
        for (case, holds, expected) in rows {
            let builder = Arc::new(HoldingBuilder { holds, sync: serde_json::from_value(sync.clone()).unwrap(), ensured: Mutex::new(Vec::new()) });
            let state = ::shared::test_repo::TempDir::new("sync-ensure-once");
            let mut engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None))
                .with_builder(builder.clone())
                .with_vcs_root(Arc::new(|_| Some(PathBuf::from("/r"))));
            engine.state_dir = Some(state.path.clone());
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
            assert_eq!(reply(&session, json!({"root":"/r","op":"sync"}))["result"], expected, "{case}");
            assert_eq!(*builder.ensured.lock().unwrap(), vec![(PathBuf::from("/r"), PathBuf::from("/r"))], "{case}");
        }
    }

    #[test]
    fn zit_contention_is_a_named_error() {
        let builder = builder(Some(Err(WatchSyncError::LockUnavailable("held".into()))));
        assert_eq!(reply(&session(Some(builder)), json!({"root":"/r","op":"sync"}))["error"], json!({"code":-32603,"message":"held","data":{"errorName":"LockUnavailableError"}}));
    }

    #[test]
    fn zit_failure_is_a_named_error() {
        let builder = builder(Some(Err(WatchSyncError::Failed("x".into()))));
        assert_eq!(reply(&session(Some(builder)), json!({"root":"/r","op":"sync"}))["error"], json!({"code":-32603,"message":"x","data":{"errorName":"Error"}}));
    }

    #[test]
    fn zit_stopped_builder_is_not_routed() {
        assert_eq!(reply(&session(Some(builder(None))), json!({"root":"/r","op":"sync"}))["result"], json!({"routed":false,"reason":"the index builder is not running"}));
    }

    #[test]
    fn zit_sync_asks_the_builder_in_the_requests_folder() {
        assert_no_data_dir_env();
        let rows = [
            ("in .custom", json!({"root":"/r","op":"sync","folder":".custom"}), Some(".custom".to_string())),
            ("no folder", json!({"root":"/r","op":"sync"}), None),
        ];
        for (case, params, folder) in rows {
            let builder = builder(None);
            reply(&session(Some(builder.clone())), params);
            assert_eq!(*builder.asked_in.lock().unwrap(), [("sync_in", PathBuf::from("/r"), folder)], "{case}");
        }
    }

    #[test]
    fn zit_init_and_index_send_each_progress_report_as_an_index_write_event_line_before_the_reply() {
        let init = json!({"routed":true,"result":{"outcome":"alreadyInitialized","root":"/r"}});
        let index = json!({"routed":true,"result":build_json()});
        let progress: Arc<dyn ProjectBuilder> = Arc::new(ProgressBuilder);
        let plain: Arc<dyn ProjectBuilder> = Arc::new(FakeBuilder::default());
        let rows = [
            ("init reporting", progress.clone(), "init", init.clone(), &PROGRESS_LINES[..]),
            ("index reporting", progress, "index", index.clone(), &PROGRESS_LINES[..]),
            ("init without reports", plain.clone(), "init", init, &[][..]),
            ("index without reports", plain, "index", index, &[][..]),
        ];
        for (case, builder, op, expected, lines) in rows {
            let request = json!({"jsonrpc":"2.0","id":3,"method":"ccting/indexWrite","params":{"root":"/r","op":op}});
            let mut events = Vec::new();
            let answer = builder_session(builder).handle_line_with_events(&request.to_string(), &mut |line| events.push(line.to_string()));
            let parse = |line: &str| serde_json::from_str::<Value>(line).unwrap();
            assert_eq!(events.iter().map(|line| parse(line)).collect::<Vec<_>>(), lines.iter().map(|line| parse(line)).collect::<Vec<_>>(), "{case}");
            assert_eq!(parse(&answer.unwrap())["result"], expected, "{case}");
        }
    }

    #[test]
    fn zit_pending_sync_carries_the_builders_queue_place() {
        let building = json!({"routed":true,"result":{"building":true}});
        for (case, queue_place, expected) in [
            ("queued", Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 }), json!({"routed":true,"result":{"building":true,"queuePlace":2}})),
            ("running", Some(QueuePlace::Running), building.clone()),
            ("no answer", None, building),
        ] {
            let builder = Arc::new(FakeBuilder {
                answer: Some(Err(WatchSyncError::NotHeld("unavailable".into()))),
                ensure_answer: ProjectEnsureOutcome::Building { root: "/r".into() },
                queue_place,
                ..Default::default()
            });
            assert_eq!(reply(&session(Some(builder.clone())), json!({"root":"/r","op":"sync"}))["result"], expected, "{case}");
            assert_eq!(*builder.queue_asks.lock().unwrap(), [true]);
        }
    }

    #[test]
    fn zit_held_sync_distinguishes_rebuilding_from_unheld() {
        let pending = json!({"routed":true,"result":{"building":true}});
        let unheld = json!({"routed":false,"reason":"unavailable"});
        let building = || ProjectEnsureOutcome::Building { root: "/repo".into() };
        for (case, ensure_answer, old_format, place, expected) in [
            ("building", building(), false, None, pending.clone()),
            ("older format", ProjectEnsureOutcome::default(), true, None, pending),
            ("older format queued", ProjectEnsureOutcome::default(), true, Some(QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 }), json!({"routed":true,"result":{"building":true,"queuePlace":0}})),
            ("cold build queued", ProjectEnsureOutcome::default(), true,
                Some(QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 2 }),
                json!({"routed":true,"result":{"building":true,"queuePlace":0,"coldBuildsAhead":2}})),
            ("current format", ProjectEnsureOutcome::default(), false, None, unheld),
            ("current format queued", ProjectEnsureOutcome::default(), false, Some(QueuePlace::Queued { jobs_ahead: 2, cold_builds_ahead: 0 }), json!({"routed":true,"result":{"building":true,"queuePlace":2}})),
            ("over the lineage ceiling", ProjectEnsureOutcome::OverCeiling { root: "/r".into(), levels: 9 }, true, None, json!({"lineageGuidance": GUIDANCE})),
        ] {
            let builder = FakeBuilder {
                answer: Some(Err(WatchSyncError::NotHeld("unavailable".into()))),
                ensure_answer,
                ..Default::default()
            };
            let answer = super::super::session_index_write::held_sync(
                &builder, Path::new("/repo"), None, false, &|| place.clone(), || old_format,
            );
            assert_eq!(answer.unwrap(), expected, "{case}");
        }
    }
}
