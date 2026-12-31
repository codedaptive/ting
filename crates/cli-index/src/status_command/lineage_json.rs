use ::serde_json::{json, Value};
use ::server_core::projects::{StatusLineageRead, StatusLineageRowGraph};

pub(super) fn lineage_json(read: &StatusLineageRead) -> Value {
    let StatusLineageRead::Read(rows) = read else {
        return Value::Null;
    };
    Value::Array(rows.iter().map(|row| json!({
        "branch": row.branch,
        "parent": row.parent,
        "scopeDigest": row.scope_digest,
        "newest": row.newest.as_ref().map(graph),
        "inProgress": row.in_progress.as_ref().map(graph),
        "pinned": row.pinned.as_ref().map(graph),
    })).collect())
}

fn graph(graph: &StatusLineageRowGraph) -> Value {
    json!({"id": graph.identity, "commit": graph.commit, "state": graph.state.as_str()})
}
