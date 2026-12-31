use super::set_candidates::set_candidates;
use crate::io::{search_project, ProjectIo};
use crate::orphans::orphaned_by::find_orphaned_by;
use crate::store::orphans_store_over;
use ::graph::graph::reader::GraphReader;
use ::server_core::projects::ProjectHandle;
use ::shared::git::default_vcs;
use ::shared::Node;
use ::tool_support::completeness::{nodes_completeness, reason_details, used_records, ReasonKind};
use ::tool_support::folder::sparse_top_of;
use ::tool_support::handlers::xiu::{files_json, SymbolId};
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};

pub(super) fn orphaned_by_read(project: &IndexedProject, looked_up: &[Node]) -> OneStateAnswer {
    let graph = project.graph();
    let ids: Vec<String> = looked_up.iter().map(|n| n.id.clone()).collect();
    let current = graph.nodes_by_ids(&ids);
    let set: Vec<Node> = looked_up.iter().map(|n| current.get(&n.id).unwrap_or(n).clone()).collect();
    let search = |pattern: &str, max_hits: usize| search_project(project, pattern, max_hits);
    let top = sparse_top_of(&default_vcs(), project.root());
    let io = ProjectIo { project, top: &top, search: &search };
    let step = match find_orphaned_by(&orphans_store_over(graph.store()), &io, &ids, &set_candidates(graph, &set)) {
        Ok(step) => step,
        Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
    };
    let found: Vec<String> = step.orphaned.into_iter().map(|n| n.id).collect();
    let by_id = graph.nodes_by_ids(&found);
    let mut orphaned: Vec<&Node> = found.iter().filter_map(|id| by_id.get(id)).collect();
    orphaned.sort_by_cached_key(|n| (n.file_path.clone(), n.start_line, symbol_id(n)));
    let named: Vec<&Node> = set.iter().chain(orphaned.iter().copied()).collect();
    let paths: Vec<&str> = named.iter().map(|n| n.file_path.as_str()).collect();
    let mut completeness = nodes_completeness(project, named.iter().copied(), 0, None);
    if let Some(why) = &step.not_run {
        completeness.add(reason_details(ReasonKind::NotRun, 0, &[why]));
    }
    let body = json!({
        "ids": set.iter().map(symbol_id).collect::<Vec<_>>(),
        "orphaned": orphaned.iter().map(|n| entry(n)).collect::<Vec<_>>(),
        "files": files_json(project, &top, &paths),
    });
    OneStateAnswer::Answer {
        body: serde_json::to_string_pretty(&body).unwrap_or_default(),
        tail: String::new(),
        completeness: Some(completeness),
        used: used_records(project, paths.iter().copied()),
    }
}

/// The node's id, `<file>::<qualified name>` (rule 34).
fn symbol_id(n: &Node) -> String {
    SymbolId { file: n.file_path.clone(), qualified_name: n.qualified_name.clone() }.to_string()
}

fn entry(n: &Node) -> Value {
    json!({
        "id": symbol_id(n),
        "name": n.name,
        "kind": n.kind.to_string(),
        "file": n.file_path,
        "start_line": n.start_line,
        "end_line": n.end_line,
    })
}
