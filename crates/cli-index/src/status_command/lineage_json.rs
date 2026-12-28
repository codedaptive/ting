use ::serde_json::{json, Value};
use ::server_core::projects::StatusLineageRead;
use ::store::registry::LineageGraph;

pub(super) fn lineage_json(read: &StatusLineageRead) -> Value {
    let StatusLineageRead::Read(rows) = read else {
        return Value::Null;
    };
    Value::Array(rows.iter().map(|row| json!({
        "branch": row.step.branch,
        "parent": row.step.parent,
        "scopeDigest": row.step.scope_digest,
        "newest": row.graphs.newest.as_ref().map(graph),
        "inProgress": row.graphs.in_progress.as_ref().map(graph),
        "pinned": row.graphs.pinned.as_ref().map(graph),
    })).collect())
}

fn graph(graph: &LineageGraph) -> Value {
    json!({"id": graph.graph_id, "commit": graph.commit, "state": graph.state.as_str()})
}
