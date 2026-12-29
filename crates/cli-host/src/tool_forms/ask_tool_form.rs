use ::cli_support::{ask_server_tool, CalledTool, ControlFailure};
use ::shared::PROGRAM_NAME;
use serde_json::{Map, Value};
use std::io::Write;
use std::path::Path;

pub(crate) fn ask_tool_form(
    tool: &str,
    mut arguments: Map<String, Value>,
    start: &Path,
    err: &mut dyn Write,
) -> Result<CalledTool, String> {
    let no_index = || format!("✗ no Ting index at {} — run `{PROGRAM_NAME} init` first", start.display());
    arguments.insert("projectPath".to_string(), Value::String(start.to_string_lossy().into_owned()));
    let env = |name: &str| std::env::var(name).ok();
    ask_server_tool(&env, tool, arguments, start, err).map_err(|failure| match failure {
        ControlFailure::NotInitialized | ControlFailure::NotInitializedWithUnreadLineage => no_index(),
        ControlFailure::Failed(why) => format!("✗ {why}"),
    })
}
