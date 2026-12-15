use builder_protocol::BuilderFreshness;
use serde_json::{json, Value};
use server_builder_fake::RecordingBuilder;
use project_fake::open_fake_project;
use server_core_projects::projects::OpenProjects;
use server_core_tools::protocol::ToolRegistry;
use server_host_session::engine::Engine;
use server_host_session::protocol::Session;
use std::path::Path;

pub(super) const HANDLER_TEXT: &str = "the handler ran";

pub(super) fn engine(registry: ToolRegistry) -> Engine {
    Engine::new(registry, OpenProjects::new(open_fake_project(), None))
}

pub(super) fn roots(indexes: &[(&Path, Option<&str>)]) -> root_memory::MemoryRoots {
    let mut roots = root_memory::MemoryRoots::default();
    for (root, folder) in indexes {
        roots.indexes.insert((root.to_path_buf(), folder.map(str::to_owned)));
    }
    roots
}

/// The server's own data folder (`server_core::anchor::server_data_folder`, compared by `same_data_folder`) is read
/// only from this process's `CCTING_DIR`, so it must be unset here: a test whose rows depend on the data folder fails
/// here when it is set rather than passing on the wrong folder.
pub(super) fn assert_no_data_dir_env() {
    assert!(
        std::env::var_os("CCTING_DIR").is_none(),
        "run with CCTING_DIR unset: the server's own data folder is read from it"
    );
}

pub(super) fn fresh(root: &Path) -> BuilderFreshness {
    BuilderFreshness {
        root: root.to_string_lossy().into_owned(),
        watching: true,
        degraded_reason: None,
        recovering: false,
        pending_files: Vec::new(),
    }
}

pub(super) fn ensures(builder: &RecordingBuilder<watch_sync_errors::WatchSyncError, tool_protocol::PathsSync>) -> Vec<String> {
    builder.asked().into_iter().filter(|line| line.starts_with("ensure ")).collect()
}

pub(super) fn call(session: &Session, path: &Path) -> Value {
    let request = json!({
        "jsonrpc": "2.0", "id": 71, "method": "tools/call",
        "params": {"name": "explore", "arguments": {"projectPath": path}}
    });
    serde_json::from_str(&session.handle_line(&request.to_string()).unwrap()).unwrap()
}

pub(super) fn assert_text(reply: Value, expected: &str) {
    assert!(reply.get("error").is_none(), "{reply}");
    assert!(reply["result"].get("isError").is_none(), "{reply}");
    assert_eq!(reply["result"], json!({"content": [{"type": "text", "text": expected}]}));
}
