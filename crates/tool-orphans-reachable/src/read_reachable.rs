//! `read_reachable`: B2's read in one state of the index.
//!
//! It reads the index and files on disk, so it has no unit test. The integration tests
//! `crates/tessera/tests/tools/xiu_reachable.rs` and `crates/tessera/tests/tools/xiu_reachable_workspace.rs` prove
//! it through `answer_reachable`.

use super::reachable_json::reachable_json;
use tool_orphans_io::{search_project, ProjectIo};
use crate::reach::{find_reach, FolderShape};
use tool_orphans_store::orphans_store_over;
use ::resolve::workspace_unit;
use ::resolve_base::store_context::StoreContext;
use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use ::tool_support::completeness::{nodes_completeness, used_records};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;

/// `target`'s reach (`find_reach`, over the index, the project's files, the workspace units `workspace_unit` reads
/// through a `StoreContext` over the index and the root, and `shape`) as the answer's parts: the body
/// `reachable_json` gives; the completeness of `nodes_completeness` over `target`, with the guessed `by` uses as
/// `name-only`; and the records of the target's file and every `by` entry's file. A failed store read is the
/// `tool_failure` with its message.
pub(super) fn read_reachable(project: &IndexedProject, target: &Node, shape: &FolderShape) -> OneStateAnswer {
    let search = |pattern: &str, max_hits: usize| search_project(project, pattern, max_hits);
    let io = ProjectIo { root: project.root(), search: &search };
    let ctx = StoreContext::new(project.graph().store(), project.root());
    let unit_of = |file: &str| workspace_unit(&ctx, file);
    let reach = match find_reach(&orphans_store_over(project.graph().store()), &io, &unit_of, &target.id, shape) {
        Ok(reach) => reach,
        Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
    };
    let paths: Vec<&str> =
        std::iter::once(target.file_path.as_str()).chain(reach.by.iter().map(|u| u.file.as_str())).collect();
    let guessed = reach.by.iter().filter(|u| u.guess).count();
    OneStateAnswer::Answer {
        body: serde_json::to_string_pretty(&reachable_json(project, target, &reach, &paths)).unwrap_or_default(),
        tail: String::new(),
        completeness: Some(nodes_completeness(project, [target], guessed, None)),
        used: used_records(project, paths.iter().copied()),
    }
}
