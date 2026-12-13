//! `ToolFormIndexGate`: the nested-repo check of the blast and orphans forms, asked by the server (fork
//! blast/extension.ts `registerBlastCommand`'s root choice, with queries/shared/nested-repo.ts
//! `isUncoveredNestedRepo`; the fork's orphans/extension.ts:29-36 resolves its project the same way).

use super::has_files_under::has_files_under;
use repo_state_worktrees::nested_repository_below;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::CliIndexGate;
use shared_git::default_vcs;
use ::tool_support::project::with_indexed_project;
use std::path::Path;

/// The server's CLI index gate for `<program> blast` and `<program> orphans`: their tool calls
/// (`blast`, `orphans`) are uncovered when the start is in a git repository nested below the
/// index root (`nested_repository_below`) and the index, opened through the server's table in the data folder the
/// request names (`open_in`), holds no file under it; the start then has no index of its own. An index that cannot
/// be opened, or whose files cannot be read, is no evidence the repository is left out, so it counts as covering
/// it. Every other tool is covered.
pub struct ToolFormIndexGate;

impl CliIndexGate for ToolFormIndexGate {
    fn uncovered(
        &self,
        tool: &str,
        start: &Path,
        index_root: &Path,
        folder: Option<&str>,
        projects: &OpenProjects,
    ) -> bool {
        if !matches!(tool, "blast" | "orphans") {
            return false;
        }
        let Some(nested) = nested_repository_below(&default_vcs(), start, index_root) else {
            return false;
        };
        let Ok(handle) = projects.open_in(index_root, folder) else {
            return false;
        };
        with_indexed_project(handle.as_ref(), |project| project.graph().store().all_files())
            .is_some_and(|files| files.is_ok_and(|files| !has_files_under(&files, &nested.rel_path)))
    }
}
