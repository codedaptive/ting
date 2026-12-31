use ::server_core::projects::{StatusLineageRead, StatusLineageRowGraph};
use ::tool_status::handlers::status::{StatusLineage, StatusLineageGraph, StatusLineageStep};

pub fn status_lineage_of(read: &StatusLineageRead) -> StatusLineage {
    let StatusLineageRead::Read(rows) = read else {
        return StatusLineage::NotRead;
    };
    StatusLineage::Read(rows.iter().map(|row| StatusLineageStep {
        branch: row.branch.as_deref().unwrap_or("none").into(),
        parent: row.parent.clone(),
        scope_digest: row.scope_digest.as_deref().unwrap_or("none").into(),
        newest: row.newest.as_ref().map(graph),
        in_progress: row.in_progress.as_ref().map(graph),
        pinned: row.pinned.as_ref().map(graph),
    }).collect())
}

fn graph(graph: &StatusLineageRowGraph) -> StatusLineageGraph {
    StatusLineageGraph {
        id: graph.identity.as_deref().unwrap_or("none").into(),
        commit: graph.commit.clone(),
        state: graph.state.as_str().into(),
    }
}
