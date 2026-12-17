//! `edge_label`: how a callers or callees line names a relationship that is not a plain call.

use serde_json::Value;

use shared_model::{Edge, EdgeKind};

/// The fork's `edgeLabel`: `None` for a call; "callback registration" for a function passed as a value (fork #756,
/// metadata `fnRef: true`: where the callback is wired, not where it runs); "instantiation", "import" and
/// "reference" for those kinds; any other kind by its name.
pub fn edge_label(edge: &Edge) -> Option<String> {
    if edge.kind == EdgeKind::Calls {
        return None;
    }
    let fn_ref = edge.metadata.as_ref().and_then(|m| m.get("fnRef")) == Some(&Value::Bool(true));
    let label = match edge.kind {
        _ if fn_ref => "callback registration",
        EdgeKind::Instantiates => "instantiation",
        EdgeKind::Imports => "import",
        EdgeKind::References => "reference",
        other => other.as_str(),
    };
    Some(label.to_string())
}
