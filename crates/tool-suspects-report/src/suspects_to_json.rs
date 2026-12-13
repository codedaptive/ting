//! `suspects_to_json`: the JSON report (fork `suspectsToJson`).

use super::{confidence_json, Suspect, SuspectEdge, SuspectFlag};
use serde_json::{json, Value};

/// `{"version": 1, "suspects": [...]}` with every key in the fork's field order (serde_json keeps insertion order in
/// this workspace) and a missing line or reference name as `null`.
pub fn suspects_to_json(suspects: &[Suspect]) -> Value {
    json!({
        "version": 1,
        "suspects": suspects.iter().map(suspect_json).collect::<Vec<_>>(),
    })
}

fn suspect_json(s: &Suspect) -> Value {
    json!({
        "targetId": s.target_id,
        "targetName": s.target_name,
        "targetQualifiedName": s.target_qualified_name,
        "targetKind": s.target_kind,
        "targetFile": s.target_file,
        "targetLine": s.target_line,
        "language": s.language,
        "flags": flags_json(&s.flags),
        "definitions": s.definitions,
        "score": s.score,
        "edgeCount": s.edge_count,
        "edges": s.edges.iter().map(edge_json).collect::<Vec<_>>(),
    })
}

fn edge_json(e: &SuspectEdge) -> Value {
    json!({
        "callerId": e.caller_id,
        "callerName": e.caller_name,
        "callerFile": e.caller_file,
        "line": e.line,
        "refName": e.ref_name,
        "resolvedBy": e.resolved_by,
        "confidence": confidence_json(e.confidence),
        "flags": flags_json(&e.flags),
    })
}

fn flags_json(flags: &[SuspectFlag]) -> Vec<&'static str> {
    flags.iter().map(|flag| flag.as_str()).collect()
}
