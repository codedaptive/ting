//! A tool call opens its root in the call's data folder: a CLI session's named folder, else the server's own.

use std::sync::{Arc, Mutex};

use serde_json::{json, Map, Value};

use ::graph_data::WorktreeIndexMismatch;
use ::server_core_allowlist::allowlist::ToolAllowlist;
use ::server_core_projects::projects::{OpenProjects, ProjectOpener, ProjectOpenerIn};
use ::tool_protocol::{SessionCall, ToolResult};
use ::shared::test_support::TempDir;
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::database_path_in;
use ::store_handle::Store;

use ::tool_support_project::{open_indexed_project, open_indexed_project_in};
use ::tool_support_project::index_root_fixture_tests::{index_at, wire_call};
use ::tool_support_registry::ProjectTool;

fn unused(_: &dyn tool_protocol::ProjectHandle, _: &Map<String, Value>, _: Option<&WorktreeIndexMismatch>) -> ToolResult {
    ToolResult::text("unused")
}

/// The name of the data folder the opened project's database is in.
fn data_folder(project: &dyn tool_protocol::ProjectHandle, _: &Map<String, Value>, _: Option<&WorktreeIndexMismatch>) -> ToolResult {
    let layer = project.graph().layer_id();
    let folder = layer.path().parent().and_then(|dir| dir.file_name());
    ToolResult::text(folder.map(|name| name.to_string_lossy().into_owned()).unwrap_or_default())
}

#[derive(Clone, Copy, Debug)]
enum Form<'a> {
    Bare,
    Cli(Option<&'a str>),
    McpWithFolder(&'a str),
}

fn zit_answer_call_opens_the_root_in_the_calls_data_folder() {
    assert!(std::env::var_os("CCTING_DIR").is_none(), "run with CCTING_DIR unset: the server's own data folder is read from it");
    let tmp = TempDir::new("answer-call-folder");
    let root = tmp.path.clone();
    index_at(&root, &["server.rs"]);
    Store::open_writer(&database_path_in(&root, Some("cli-data"))).unwrap().close().unwrap();
    let tool = ProjectTool { name: "sample", definition: || json!({}), answer: unused, worktree_notice: false };
    let rows = [
        ("cli session, named folder", Form::Cli(Some("cli-data")), "cli-data"),
        ("cli session, folder unset", Form::Cli(None), DEFAULT_INDEX_DIR),
        ("mcp session with a folder and no cli root", Form::McpWithFolder("cli-data"), DEFAULT_INDEX_DIR),
        ("bare call", Form::Bare, DEFAULT_INDEX_DIR),
    ];
    let mut failures = Vec::new();
    for (row, form, expected) in rows {
        let opener: ProjectOpener = Arc::new(open_indexed_project);
        let opener_in: ProjectOpenerIn = Arc::new(|root, name| open_indexed_project_in(root, Some(name)));
        let projects = Arc::new(OpenProjects::new(opener, None).with_opener_in(opener_in));
        let call = wire_call(&root, &root, json!({}), &projects);
        let slot = Mutex::new(None);
        let allowlist = ToolAllowlist::default();
        let session = SessionCall::new(&slot, false, &allowlist);
        let answered = match form {
            Form::Bare => tool.call_with_answer(&call, false, data_folder),
            Form::Cli(folder) => tool.call_with_session_answer(
                &call,
                &session.with_cli_index_root(&root).with_cli_folder(folder),
                data_folder,
            ),
            Form::McpWithFolder(folder) => {
                tool.call_with_session_answer(&call, &session.with_cli_folder(Some(folder)), data_folder)
            }
        };
        match answered {
            Ok(result) if result.content[0].text == expected => {}
            other => failures.push(format!("{row}: expected {expected:?}, got {other:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_answer_call_opens_the_root_in_the_calls_data_folder,
    );
}
