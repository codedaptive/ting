use super::fixture::{assert_no_data_dir_env, marker, marker_in};
use project_fake::open_fake_project;
use server_core::projects::OpenProjects;
use ::tool_protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;
use serde_json::{json, Value};
use server_host_builder::builder::{ProjectBuilder, ProjectEnsureOutcome};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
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

/// Answers with the request it was given and whether it has a fresh-sync handle, and counts its calls; picks its
/// own index when `own_index`, and then picks `own_root`.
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
            stdout: format!("{} {:?} {}\n", request.command, request.args, call.index_root.display()),
            stderr: format!("fresh sync: {}\n", call.fresh_sync.is_some()),
            exit_code: 3,
        }
    }

    fn picks_its_own_index(&self) -> bool {
        self.own_index
    }

    fn own_index_root(&self, _request: &CliCommandRequest) -> Option<PathBuf> {
        self.own_root.clone()
    }
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 9, "method": "ccting/cliCommand", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

#[test]
fn cli_command_picks_the_root_in_the_requests_folder() {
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
        registry.register_cli_command(
            "callers",
            Box::new(RequestProbe { calls: Arc::new(AtomicUsize::new(0)), own_index: false, own_root: None }),
        );
        tool_protocol::contracts::cli_command(registry.cli_command("callers").unwrap(),
            &serde_json::from_value(json!({"command":"callers", "args":[], "start":sub_path, "launchDir":root})).unwrap(),
            false, None);
        let engine =
            Engine::new(registry, OpenProjects::new(open_fake_project(), None)).with_builder(builder.clone());
        let session = Session::shared(None, &[], Arc::new(engine)).with_control_client(true);
        let params =
            json!({"command": "callers", "args": [], "launchDir": "/launch", "start": sub_path, "folder": folder});
        assert_eq!(
            reply(&session, params)["result"],
            json!({"stdout": format!("callers [] {given}\n"), "stderr": format!("fresh sync: {fresh_sync}\n"), "exitCode": 3}),
            "{case}"
        );
        assert_eq!(*builder.holds.lock().unwrap(), expected_holds, "{case}");
    }
}
