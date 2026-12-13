//! `reachable_json`: B2's JSON body (server spec rule 60).
//!
//! It reads the index's nodes and files on disk, so it has no unit test. The integration test
//! `crates/tessera/tests/tools/xiu_reachable.rs` proves it through `answer_reachable`.

use crate::reach::Reach;
use ::graph::graph::reader::GraphReader;
use ::shared::Node;
use ::tool_support::handlers::xiu::{files_json, SymbolId};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Value};

/// `{"id", "reached", "by", "from_outside", "files"}` for `target`'s `reach`: each `by` entry `{id, file, line,
/// kind}`, its id the holding symbol's `<file>::<qualified name>` (null at file level, or when the index no longer
/// holds that symbol), ordered by file, line, id (null first), then kind (a pick: the spec gives no order); `files` is `files_json` of
/// `paths`, one entry per file named.
pub(super) fn reachable_json(project: &IndexedProject, target: &Node, reach: &Reach, paths: &[&str]) -> Value {
    let ids: Vec<String> = reach.by.iter().filter_map(|u| u.source.clone()).collect();
    let nodes = project.graph().nodes_by_ids(&ids);
    let mut by: Vec<(&str, u32, Option<String>, &str)> = reach
        .by
        .iter()
        .map(|u| (u.file.as_str(), u.line, u.source.as_ref().and_then(|id| nodes.get(id)).map(symbol_id), u.kind))
        .collect();
    by.sort();
    let by: Vec<Value> =
        by.into_iter().map(|(file, line, id, kind)| json!({"id": id, "file": file, "line": line, "kind": kind})).collect();
    json!({
        "id": symbol_id(target),
        "reached": reach.reached,
        "by": by,
        "from_outside": reach.from_outside,
        "files": files_json(project, paths),
    })
}

/// `node`'s id, `<file>::<qualified name>` (rule 34).
fn symbol_id(node: &Node) -> String {
    SymbolId { file: node.file_path.clone(), qualified_name: node.qualified_name.clone() }.to_string()
}
