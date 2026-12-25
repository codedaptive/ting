// codechi:test rit
use super::Session;
use crate::builder::{ProjectBuilder, ProjectEnsureOutcome};
use crate::engine::Engine;
use ::builder::registry::{ProjectKind, RegisteredProject};
use ::server_core::projects::{open_fake_project, OpenProjects};
use ::server_core::protocol::ToolRegistry;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type Answer = Option<Result<RegisteredProject, WatchSyncError>>;

struct FakeBuilder {
    answer: Answer,
    asked: Mutex<Vec<(PathBuf, String, ProjectKind, Option<String>)>>,
}

impl ProjectBuilder for FakeBuilder {
    fn ensure(&self, _: &Path, _: &Path) -> ProjectEnsureOutcome { ProjectEnsureOutcome::None { worktree: None, unbuilt: None } }
    fn release(&self, _: &Path) {}
    fn stop(&self) {}
    fn register(&self, root: &Path, base: &str, kind: ProjectKind, folder: Option<&str>) -> Answer {
        self.asked.lock().unwrap().push((root.to_owned(), base.to_string(), kind, folder.map(str::to_string)));
        self.answer.clone()
    }
}

fn record() -> RegisteredProject {
    RegisteredProject { root: "/r".into(), common_dir: None, flags: 0, registered_at: "2026-12-03T00:00:00Z".into(), seed_nonce: None }
}

#[test]
fn project_register_asks_the_builder_in_the_folder_the_cli_names() {
    let mut rows: Vec<(&str, Option<Value>, Option<String>)> = vec![
        ("folder named", Some(json!(".ccting-alt")), Some(".ccting-alt".to_string())),
        ("folder null", Some(Value::Null), None),
        ("folder left out", None, None),
    ];
    if std::env::var_os("CCTING_DIR").is_none() {
        rows.push(("the default folder named", Some(json!(::store::location::DEFAULT_INDEX_DIR)), None));
    }
    for (case, folder, expected) in rows {
        let mut params = json!({"root": "/r", "base": "/b", "kind": "overlay"});
        if let Some(folder) = folder {
            params["folder"] = folder;
        }
        let builder = Arc::new(FakeBuilder { answer: Some(Ok(record())), asked: Mutex::new(Vec::new()) });
        let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        assert!(session.project_register(Some(&params)).is_ok(), "{case}");
        let asked = builder.asked.lock().unwrap().clone();
        assert_eq!(asked, [(PathBuf::from("/r"), "/b".to_string(), ProjectKind::Overlay, expected)], "{case}");
    }
}

mod integration {
    use super::*;

    #[test]
    fn zit_project_register_checks_its_params_and_answers_with_the_builders_registration() {
        let ok = |r: Value| json!({"result": r});
        let err = |code: i64, message: &str| json!({"error": {"code": code, "message": message}});
        let good = json!({"root": "/r", "base": "/b", "kind": "overlay"});
        let failed = Some(Err(WatchSyncError::Failed("the base /b is the folder itself".into())));
        let rows: [(&str, bool, Option<Answer>, Value, Value); 9] = [
            ("not the control client", false, Some(Some(Ok(record()))), good.clone(), err(-32600, "ccting/projectRegister is only for the ccting CLI")),
            ("missing root", true, Some(None), json!({"base": "/b", "kind": "overlay"}), err(-32602, "Missing root")),
            ("relative root", true, Some(None), json!({"root": "r", "base": "/b", "kind": "overlay"}), err(-32602, "The root must be an absolute path: r")),
            ("missing base", true, Some(None), json!({"root": "/r", "kind": "overlay"}), err(-32602, "Missing base")),
            ("bad kind", true, Some(None), json!({"root": "/r", "base": "/b", "kind": "layer"}), err(-32602, "Unknown kind: layer")),
            ("no builder", true, None, good.clone(), err(-32603, "the server has no index builder")),
            ("builder not running", true, Some(None), good.clone(), err(-32603, "the index builder is not running")),
            ("builder refuses", true, Some(failed), good.clone(), err(-32603, "the base /b is the folder itself")),
            ("registered", true, Some(Some(Ok(record()))), good.clone(),
                ok(json!({"root": "/r", "commonDir": null, "flags": 0, "registeredAt": "2026-12-03T00:00:00Z"}))),
        ];
        for (case, control, answer, params, expected) in rows {
            let builder = answer.map(|answer| Arc::new(FakeBuilder { answer, asked: Mutex::new(Vec::new()) }));
            let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
            let engine = match &builder { Some(b) => engine.with_builder(b.clone()), None => engine };
            let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(control);
            let request = json!({"jsonrpc": "2.0", "id": 3, "method": "ccting/projectRegister", "params": params});
            let mut reply: Value = serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap();
            let reply = json!({"result": reply["result"].take(), "error": reply["error"].take()});
            let wanted = json!({"result": expected["result"], "error": expected["error"]});
            assert_eq!(reply, wanted, "{case}");
            let asked = builder.map(|b| b.asked.lock().unwrap().clone()).unwrap_or_default();
            let asked_ok = match case {
                "builder not running" | "builder refuses" | "registered" => asked == [(PathBuf::from("/r"), "/b".to_string(), ProjectKind::Overlay, None)],
                _ => asked.is_empty(),
            };
            assert!(asked_ok, "{case}: the builder was asked {asked:?}");
        }
    }
}
