use super::{
    answer_at, answer_path, behind, candidates_json, catch_up, id_file, not_found, path_read,
    symbol_lookup, unread_id_answer, AnswerSource, PathRead,
};
use crate::checkpoint::BudgetedSync;
use crate::folder::sparse_top_of;
use crate::project::IndexedProject;
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::Node;
use serde_json::Value;
use std::cell::LazyCell;
use std::collections::HashMap;

pub fn lookup_target(
    project: &IndexedProject,
    query: &str,
    fresh_sync: Option<BudgetedSync<'_>>,
) -> Result<Node, Value> {
    let id_file = id_file(project, query);
    let id = id_file.as_ref().map(|(id, _)| id);
    let mut matches = symbol_lookup(project, query, id);
    let top = LazyCell::new(|| sparse_top_of(&default_vcs(), project.root()));
    if let Some(fresh_sync) = fresh_sync {
        if behind(project, &top, &matches.nodes, id_file.as_ref()) {
            catch_up(project, fresh_sync);
            matches = symbol_lookup(project, query, id);
        }
    }
    let mut paths = HashMap::new();
    if let Some((id, _)) = id_file {
        let source = match path_read(project, &top, &id.file) {
            PathRead::Unread(kind) => return Err(unread_id_answer(query, &id.file, kind)),
            PathRead::View(bytes) => bytes.map(AnswerSource::Bytes),
            PathRead::Folder => path_within_root_in(project.file_source(), project.root(), &id.file)
                .map(AnswerSource::Path),
        };
        paths.insert(id.file, source);
    }
    matches.nodes.retain(|node| {
        paths
            .entry(node.file_path.clone())
            .or_insert_with(|| answer_path(project, &top, &node.file_path))
            .is_some()
    });
    match matches.nodes.len() {
        0 => Err(not_found(query, &matches.note)),
        1 => Ok(matches.nodes.remove(0)),
        _ => {
            let answers: Vec<_> = matches
                .nodes
                .iter()
                .filter_map(|node| {
                    answer_at(
                        project,
                        &top,
                        node,
                        paths.get(&node.file_path)?.as_ref()?,
                        false,
                    )
                })
                .collect();
            Err(candidates_json(&answers))
        }
    }
}
