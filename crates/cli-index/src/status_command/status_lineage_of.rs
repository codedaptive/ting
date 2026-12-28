use ::server_core::projects::StatusLineageRead;
use ::store::registry::LineageGraph;
use ::tool_support::project::{StatusLineage, StatusLineageGraph, StatusLineagePin, StatusLineageStep};

pub fn status_lineage_of(read: &StatusLineageRead) -> StatusLineage {
    let StatusLineageRead::Read(rows) = read else {
        return StatusLineage::NotRead;
    };
    StatusLineage::Read(rows.iter().map(|row| StatusLineageStep {
        branch: row.step.branch.clone(),
        newest: row.graphs.newest.as_ref().map(graph),
        in_progress: row.graphs.in_progress.as_ref().map(graph),
        pinned: row.graphs.pinned.as_ref().map(|pin| StatusLineagePin {
            id: pin.graph_id,
            commit: pin.commit.clone(),
        }),
    }).collect())
}

fn graph(graph: &LineageGraph) -> StatusLineageGraph {
    StatusLineageGraph {
        id: graph.graph_id,
        commit: graph.commit.clone(),
        state: graph.state.as_str().into(),
    }
}
