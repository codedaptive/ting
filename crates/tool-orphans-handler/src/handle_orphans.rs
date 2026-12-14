//! `handle_orphans`: one `orphans` call on an opened project (fork index.ts `orphansToolHandler`).

use tool_protocol::ProjectHandle;
use super::{orphans_text, read_orphans_args};
use ccvcslib::{Revision, Vcs};
use tool_orphans_model::{OrphansIo, OrphansStore};
use ::tool_protocol::ToolResult;
use tool_support_arguments::tool_failure;
use serde_json::{Map, Value};

/// Port of extension.ts `orphansTool.handle` and index.ts `orphansToolHandler`: inputs of the wrong type and every
/// check `run_orphans` answers with guidance (no base, unknown ref, no merge base, stale index, a search that cannot
/// run) are success-shaped text, never an error (the fork's "errors teach abandonment"); guidance given after the index
/// was read (stale index, a search that cannot run) ends, in text, with its completeness line (`May be missing edges:`,
/// with the `not-run` reason saying why its query did not run), then its `Stale:` and `Index:` lines, or with `format`
/// json is the JSON object of `message`, `completeness`, `indexState` and `staleFiles`; a refusal before the read has
/// none of these.
/// An index layer not caught up over its base's new revision answers (`orphans_text`) the catch-up guidance with its
/// `not-run` completeness, in the same two forms. Only a failed store read that is not a stale layer (`orphans_text`'s
/// `Err`) is a tool failure. The caller supplies the store and builds file reads at the selected merge base.
pub fn handle_orphans<'a>(
    project: &dyn ProjectHandle,
    args: &Map<String, Value>,
    vcs: &dyn Vcs,
    store: &dyn OrphansStore,
    io: &dyn Fn(&Revision) -> Box<dyn OrphansIo + 'a>,
) -> ToolResult {
    let orphans_args = match read_orphans_args(args) {
        Ok(orphans_args) => orphans_args,
        Err(guidance) => return ToolResult::text(guidance),
    };
    match orphans_text(project, &orphans_args, vcs, store, io) {
        Ok(text) => ToolResult::text(text),
        Err(error) => tool_failure(&error.to_string()),
    }
}
