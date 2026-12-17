use server_builder_fake::RecordingBuilder;
use super::fixture::{assert_no_data_dir_env, roots};
use project_fake::open_fake_project;
use server_core_projects::projects::OpenProjects;
use server_tool_fake::RequestProbe;
use ::server_core_tools::protocol::ToolRegistry;
use ::shared::test_support::TempDir;
use serde_json::{json, Value};
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// One hold the builder was asked for: (project path, anchor root, folder key).
type Hold = (PathBuf, PathBuf, Option<String>);

/// A hold of `root` anchored at itself, in the folder `folder` keys.
fn held(root: &Path, folder: Option<&str>) -> Hold {
    (root.to_path_buf(), root.to_path_buf(), folder.map(str::to_string))
}

fn reply(session: &Session, params: Value) -> Value {
    let request = json!({"jsonrpc": "2.0", "id": 9, "method": "ccting/cliCommand", "params": params});
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

#[test]
fn cli_command_picks_the_root_in_the_requests_folder() {
    assert_no_data_dir_env();
    let index = TempDir::new("cli-command-folder");
    let sub = index.path.join("sub");
    let indexes = [(&index.path as &Path, Some(".custom")), (&sub, None)];
    let (root, sub_path) = (index.path.to_str().unwrap(), sub.to_str().unwrap());
    // (case, folder, root given, fresh-sync handle, holds asked)
    let rows = [
        ("folder .custom", Some(".custom"), root, true, vec![held(&index.path, Some(".custom"))]),
        ("no folder", None, sub_path, true, vec![held(&sub, None)]),
    ];
    for (case, folder, given, fresh_sync, expected_holds) in rows {
        let builder = Arc::new(RecordingBuilder::default());
        let mut registry = ToolRegistry::new();
        registry.register_cli_command(
            "callers",
            Box::new(RequestProbe(None)),
        );
        tool_protocol::contracts::cli_command(registry.cli_command("callers").unwrap(),
            &serde_json::from_value(json!({"command":"callers", "args":[], "start":sub_path, "launchDir":root})).unwrap(),
            false, None);
        let engine =
            Engine::new(registry, OpenProjects::new(open_fake_project(), None).with_root_probe(Arc::new(roots(&indexes)))).with_builder(builder.clone());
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
