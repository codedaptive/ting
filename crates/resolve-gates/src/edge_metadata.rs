//! `edge_metadata`: the metadata a resolved edge carries.

use serde_json::{json, Map, Value};

use resolve_base_model::types::ResolvedRef;
use shared_model::EdgeKind;
use shared_model::ReferenceKind;

/// The target's own metadata plus `confidence`, `resolvedBy`, `refName`, `refKind` (only when the edge kind differs
/// from the reference's, so a later re-resolution rebuilds the reference faithfully) and `fnRef: true` for a
/// function-as-value reference.
pub(crate) fn edge_metadata(
    m: &ResolvedRef,
    target_metadata: Option<&Map<String, Value>>,
    kind: EdgeKind,
) -> Map<String, Value> {
    let mut meta = target_metadata.cloned().unwrap_or_default();
    meta.insert("confidence".into(), json!(m.confidence));
    meta.insert("resolvedBy".into(), json!(m.resolved_by.as_str()));
    meta.insert("refName".into(), json!(m.original.reference_name));
    if m.original.reference_kind != ReferenceKind::Edge(kind) {
        meta.insert("refKind".into(), json!(m.original.reference_kind.as_str()));
    }
    if m.original.reference_kind == ReferenceKind::FunctionRef {
        meta.insert("fnRef".into(), json!(true));
    }
    meta
}
