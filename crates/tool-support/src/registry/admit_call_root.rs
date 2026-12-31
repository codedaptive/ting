use super::{refuse_path_argument, refuse_sensitive_path};
use crate::handlers::error_result;
use ::server_core::anchor::{index_root_admission, server_data_folder};
use ::server_core::protocol::{ToolCall, ToolResult};
use std::path::{Path, PathBuf};

pub fn admit_call_root(
    call: &ToolCall,
    has_builder: bool,
    cli_index_root: Option<&Path>,
    no_index_root: Option<&Path>,
    path_arguments: &[&str],
    validate: impl Fn(&Path) -> Option<String>,
) -> Result<Option<PathBuf>, ToolResult> {
    let picked = cli_index_root.map(Path::to_path_buf).or_else(|| {
        call.projects.select_built_root(
            &call.project_path,
            has_builder,
            server_data_folder().as_deref(),
        )
    });
    let root = picked.clone().or_else(|| no_index_root.map(Path::to_path_buf));
    if let Some(guidance) = root
        .as_deref()
        .and_then(|r| index_root_admission(&call.anchor, r))
    {
        return Err(ToolResult::text(guidance));
    }
    if let Some(refused) = path_arguments
        .iter()
        .find_map(|name| refuse_path_argument(&call.args, name))
    {
        return Err(refused);
    }
    match refuse_sensitive_path(&call.project_path, picked.as_deref(), validate) {
        Some(message) => Err(error_result(&message)),
        None => Ok(root),
    }
}
