use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::Node;
use ::tool_support::folder::sparse_top_of;
use ::tool_support::project::IndexedProject;

use super::node_code_under::node_code_under;

pub fn node_code(project: &IndexedProject, node: &Node) -> Option<String> {
    let top = sparse_top_of(&default_vcs(), project.root());
    node_code_under(project, &top, node)
}
