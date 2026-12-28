use ::serde_json::{json, Value};
use ::tool_status::handlers::status::{StatusLineage, StatusLineageGraph};

pub(super) fn lineage_json(lineage: &StatusLineage) -> Value {
    let StatusLineage::Read(steps) = lineage else {
        return Value::Null;
    };
    Value::Array(steps.iter().map(|step| json!({
        "branch": step.branch,
        "parent": step.parent,
        "scopeDigest": step.scope_digest,
        "newest": step.newest.as_ref().map(graph),
        "inProgress": step.in_progress.as_ref().map(graph),
        "pinned": step.pinned.as_ref().map(graph),
    })).collect())
}

fn graph(graph: &StatusLineageGraph) -> Value {
    json!({"id": graph.id, "commit": graph.commit, "state": graph.state})
}
