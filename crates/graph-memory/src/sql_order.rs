//! The fork's SQL orders, for the in-memory reader. Strings compare byte-wise (SQLite's BINARY collation) and a
//! missing line or column sorts first (SQLite sorts NULL first), which is what `Ord` on `String` and `Option` gives.

use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::Node;

/// Whether `kind` passes a filter; an empty filter passes every kind.
pub(super) fn kind_passes(kinds: &[EdgeKind], kind: EdgeKind) -> bool {
    kinds.is_empty() || kinds.contains(&kind)
}

/// `ORDER BY kind, target, line, col`: the kind by its text, not its declaration order.
pub(super) fn sort_outgoing(edges: &mut [Edge]) {
    edges.sort_by(|a, b| {
        (a.kind.as_str(), &a.target, a.line, a.column).cmp(&(
            b.kind.as_str(),
            &b.target,
            b.line,
            b.column,
        ))
    });
}

/// `ORDER BY kind, source, line, col`.
pub(super) fn sort_incoming(edges: &mut [Edge]) {
    edges.sort_by(|a, b| {
        (a.kind.as_str(), &a.source, a.line, a.column).cmp(&(
            b.kind.as_str(),
            &b.source,
            b.line,
            b.column,
        ))
    });
}

/// `ORDER BY file_path, start_line, id`.
pub(super) fn sort_by_file_line_id(nodes: &mut [Node]) {
    nodes.sort_by(|a, b| {
        (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id))
    });
}

/// Each id once, first occurrence kept.
pub(super) fn unique_ids(ids: &[String]) -> Vec<&String> {
    let mut out: Vec<&String> = Vec::with_capacity(ids.len());
    for id in ids {
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Push `path` unless it is already listed.
pub(super) fn push_distinct(paths: &mut Vec<String>, path: &str) {
    if !paths.iter().any(|p| p == path) {
        paths.push(path.to_string());
    }
}
