//! `lookup_target`: the one symbol a Xiu Part B answer's symbol argument names (server spec rule 57).
//!
//! It opens the index and reads files on disk, so it has no unit test. The integration tests in
//! `crates/tessera/tests/tools/xiu_references.rs`, `xiu_reachable.rs` and `xiu_orphaned_by.rs` prove it through
//! B1-B3.

use crate::{answer_of, behind, candidates_json, id_file, not_found, symbol_lookup};
use graph::disk::path_within_root;
use serde_json::Value;
use server_core::projects::ProjectHandle;
use server_core::protocol::FreshSync;
use shared::Node;
use tool_support_project::IndexedProject;
use tool_support_revision::catch_up;

/// `query`, an id or a name, looked up as `symbol` looks it up (`id_file`, `symbol_lookup`). When `fresh_sync` is
/// lent and a catch-up may change the answer (`behind`), the root is caught up once and the lookup runs again.
/// Nodes whose file is not on disk inside the root are dropped. Exactly one node left is the target. Several answer
/// `candidates_json` of their answers without source; none answers `not_found` with the name lookup's note. An id
/// of a file on disk that Tessera does not index has no nodes, so it too answers `not_found`: rule 57 gives a symbol
/// argument only those two answers.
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
        .filter(|node| path_within_root(project.root(), &node.file_path).is_some())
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
