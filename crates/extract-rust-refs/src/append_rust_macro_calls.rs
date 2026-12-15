//! `append_rust_macro_calls`: a Rust result's macro-body calls, appended as `calls` references.

use std::collections::HashSet;

use ::shared_model::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind, UnresolvedReference};

use crate::calls::read_rust_macro_calls;

/// Appends the calls read from `source`'s macro bodies to `result` as unresolved `calls` references, in the shape
/// the kernel gives its own Rust refs (no file path, language or candidates; index fills the first two). Each comes
/// from the innermost function or method whose span holds it, else from the file node. A result with no file node
/// gets nothing, and so does a source whose reading runs out of stack (`::kernel::stack`). A call that `result`
/// already holds as a `calls` ref with the same name, line and column is not appended again: the kernel reads the
/// calls in the standard expression macros' arguments (`assert!(…)`) itself, so only the calls neither it nor the
/// walker read are added. Nodes, edges and existing refs are left as they are.
pub fn append_rust_macro_calls(result: &mut ExtractionResult, source: &str) {
    let Some(file) = result.nodes.iter().find(|node| node.kind == NodeKind::File) else {
        return;
    };
    let scopes: Vec<&Node> = result
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Function | NodeKind::Method))
        .collect();
    let Ok(calls) = ::kernel::stack::run_guarded(|| Ok(read_rust_macro_calls(source))) else {
        return;
    };
    let present: HashSet<(&str, u32, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    let appended: Vec<UnresolvedReference> = calls
        .into_iter()
        .filter(|call| !present.contains(&(call.name.as_str(), call.line, call.column)))
        .map(|call| {
            let at = (call.line, call.column);
            let owner = scopes
                .iter()
                .filter(|node| {
                    (node.start_line, node.start_column) <= at
                        && at <= (node.end_line, node.end_column)
                })
                .max_by_key(|node| (node.start_line, node.start_column))
                .map_or(file, |node| *node);
            UnresolvedReference {
                from_node_id: owner.id.clone(),
                reference_name: call.name,
                reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
                line: call.line,
                column: call.column,
                file_path: None,
                language: None,
                candidates: None,
                row_id: None,
                ..Default::default()
            }
        })
        .collect();
    result.unresolved_references.extend(appended);
}
