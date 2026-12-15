//! `run_project_list`: `project list [-j]` (fork `worktree-lifecycle/cli.ts:74-89` at `4fdda779`).

use super::format_project_list::format_project_list;
use ::builder_registry::list_registered_projects;
use ::cli_support_terminal::Glyphs;
use std::io::Write;
use std::path::Path;

/// Prints every record in the registry under `state_dir` to `out` (`format_project_list`, as JSON when `json`) and
/// returns 0. A registry that cannot be read lists nothing.
pub fn run_project_list(state_dir: &Path, json: bool, glyphs: &Glyphs, out: &mut dyn Write) -> i32 {
    let _ = out.write_all(format_project_list(&list_registered_projects(state_dir), json, glyphs).as_bytes());
    0
}
