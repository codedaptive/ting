use std::path::{Path, PathBuf};
use std::sync::Arc;

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, RowKey, SchemaDeclaration, SqliteStorage, Storage,
};
use serde_json::{json, Map, Value};

use ::root_api::RepoAnchor;
use project_fake::open_fake_project;
use ::server_core_projects::projects::OpenProjects;
use ::server_core_projects::projects::ProjectOpener;
use ::tool_protocol::ToolCall;
use ::tool_protocol::ToolResult;
use ::shared::test_repo::init_repo;
use ::shared::test_support::TempDir;
use ::shared_model::Language;
use ::store_location::database_path;
use ::store_location::remove_database_files;
use ::store_schema::store_schema;
use ::store_schema::STORE_KIT_ID;
use ::store_schema::STORE_SCHEMA_VERSION;
use ::tool_status::handlers::status::handle_status_with_measure;
use ::tool_status::handlers::status::status_definition;
use ::tool_support_project::open_indexed_project;
use ::tool_support_project::test_project::TestProject;

use ::tool_support_project::index_root_fixture_tests::{
    answer as answer_with, index_at, open_table, sentinel_kept, sentinel_slot, wire_call, Form, SessionSlot, FORMS,
};
use ::tool_support_registry::project_answer::ProjectAnswer;
use ::tool_support_registry::project_tool::ProjectTool;
use cli_registry::tool_registry;

/// The registered tool named `tool`'s answer to `call`, through the shared index-root fixture.
fn answer(tool: &str, form: Form, call: &ToolCall, slot: &SessionSlot) -> ToolResult {
    let registry = tool_registry();
    answer_with(registry.get(tool).expect("the tool is registered"), form, call, slot)
}

/// A call of `tool` on `path` with `args`, in a session anchored (outside git) at `anchor`, over `projects`.
fn call(
    tool: &str,
    path: &Path,
    anchor: &Path,
    args: Value,
    projects: Arc<dyn tool_protocol::Projects>,
) -> Result<ToolResult, String> {
    let Value::Object(args) = args else {
        panic!("not an object")
    };
    tool_registry()
        .get(tool)
        .expect("the tool")
        .call(&tool_call(path, anchor, args, projects))
}

/// The wire call `call` sends: `path` as the project path, `anchor` as the session's anchor, no focus.
fn tool_call(path: &Path, anchor: &Path, args: Map<String, Value>, projects: Arc<dyn tool_protocol::Projects>) -> ToolCall {
    ToolCall {
        project_path: path.to_path_buf(),
        focus: Vec::new(),
        args,
        anchor: RepoAnchor {
            launch_dir: anchor.to_path_buf(),
            root: anchor.to_path_buf(),
            common_dir: None,
        },
        projects,
    }
}

fn indexed() -> Arc<OpenProjects> {
    let opener: ProjectOpener = Arc::new(open_indexed_project);
    Arc::new(OpenProjects::new(opener, None))
}

fn text(result: &ToolResult) -> &str {
    &result.content[0].text
}

#[path = "project_lookup.rs"]
mod project_lookup;
#[path = "project_failures.rs"]
mod project_failures;
#[path = "index_roots.rs"]
mod index_roots;
