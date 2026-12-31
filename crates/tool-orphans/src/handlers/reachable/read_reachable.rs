use super::reachable_json::reachable_json;
use crate::io::{search_project, ProjectIo};
use crate::orphans::reach::{find_reach, FolderShape};
use crate::store::orphans_store_over;
use ::resolve::workspace_unit;
use ::resolve_base::store_context::StoreContext;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::Node;
use ::tool_support::completeness::{nodes_completeness, used_records};
use ::tool_support::folder::sparse_top_of;
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;

pub(super) fn read_reachable(project: &IndexedProject, target: &Node, shape: &FolderShape) -> OneStateAnswer {
    let search = |pattern: &str, max_hits: usize| search_project(project, pattern, max_hits);
    let top = sparse_top_of(&default_vcs(), project.root());
    let io = ProjectIo { project, top: &top, search: &search };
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
        body: serde_json::to_string_pretty(&reachable_json(project, &top, target, &reach, &paths)).unwrap_or_default(),
        tail: String::new(),
        completeness: Some(nodes_completeness(project, [target], guessed, None)),
        used: used_records(project, paths.iter().copied()),
    }
}
