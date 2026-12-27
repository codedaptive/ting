use super::{answer_of, behind, candidates_json, catch_up, id_file, not_found, symbol_lookup};
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::FreshSync;
use ::shared::Node;
use serde_json::Value;

pub fn lookup_target(
    project: &IndexedProject,
    query: &str,
    fresh_sync: Option<&dyn FreshSync>,
) -> Result<Node, Value> {
    let id_file = id_file(project, query);
    let id = id_file.as_ref().map(|(id, _)| id);
    let mut matches = symbol_lookup(project, query, id);
    if let Some(fresh_sync) = fresh_sync {
        if behind(project, &matches.nodes, id_file.as_ref()) {
            catch_up(project, fresh_sync);
            matches = symbol_lookup(project, query, id);
        }
    }
    let mut nodes: Vec<Node> = matches
        .nodes
        .into_iter()
        .filter(|node| {
            path_within_root_in(project.file_source(), project.root(), &node.file_path).is_some()
        })
        .collect();
    match nodes.len() {
        0 => Err(not_found(query, &matches.note)),
        1 => Ok(nodes.remove(0)),
        _ => {
            let answers: Vec<_> = nodes.iter().filter_map(|node| answer_of(project, node, false)).collect();
            Err(candidates_json(&answers))
        }
    }
}
