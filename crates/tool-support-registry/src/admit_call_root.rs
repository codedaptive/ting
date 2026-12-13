//! `admit_call_root`: the root a tool call is answered from, or the call's refusal.

use crate::{refuse_path_argument, refuse_sensitive_path};
use ::server_core_anchor::anchor::index_root_admission;
use ::server_core_selection::anchor::{select_index_root_for_call_in, server_data_folder};
use ::tool_protocol::{ToolCall, ToolResult};
use std::path::{Path, PathBuf};
use tool_support_arguments::error_result;

/// Picks the call's root and admits it, in the fork's order. The root is `cli_index_root` when the CLI chose
/// one, else `select_index_root_for_call_in` on `projectPath` in the server's own data folder
/// (`server_data_folder`), else `no_index_root` (a tool that answers without an index passes the root it reads from
/// instead). Then, each refusal ending the call: a root outside the session's repository gets
/// `index_root_admission`'s guidance as text; each argument named in `path_arguments` gets `refuse_path_argument`'s
/// answer; a sensitive `projectPath`, or a sensitive root the CLI or selection
/// picked, gets `refuse_sensitive_path`'s message as an error answer. The fallback is not validated as a root, so
/// a missing `projectPath` passed as the fallback is admitted. `Ok(None)` means no root: no index and no fallback.
///
/// Fork src/mcp/tools.ts:3695-3727 runs path checks before getCodeGraph, which selects and refuses at
/// :2735-2736. PathRefusalError uses errorResult (:3843-3844, :10153-10157).
pub fn admit_call_root(
    call: &ToolCall,
    has_builder: bool,
    cli_index_root: Option<&Path>,
    no_index_root: Option<&Path>,
    path_arguments: &[&str],
    validate: impl Fn(&Path) -> Option<String>,
) -> Result<Option<PathBuf>, ToolResult> {
    let picked = cli_index_root.map(Path::to_path_buf).or_else(|| {
        select_index_root_for_call_in(&call.project_path, has_builder, server_data_folder().as_deref())
    });
    let root = picked.clone().or_else(|| no_index_root.map(Path::to_path_buf));
    if let Some(guidance) = root.as_deref().and_then(|r| index_root_admission(&call.anchor, r)) {
        return Err(ToolResult::text(guidance));
    }
    if let Some(refused) = path_arguments.iter().find_map(|name| refuse_path_argument(&call.args, name)) {
        return Err(refused);
    }
    match refuse_sensitive_path(&call.project_path, picked.as_deref(), validate) {
        Some(message) => Err(error_result(&message)),
        None => Ok(root),
    }
}
