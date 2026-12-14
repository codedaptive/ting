use shared_model::Node;
use tool_orphans_model::OrphanNode;

/// Keep the declaration and its exact span from a graph read.
pub(super) fn orphan_node(n: Node) -> OrphanNode {
    OrphanNode {
        kind: n.kind.as_str().to_owned(),
        language: n.language.as_str().to_owned(),
        id: n.id,
        name: n.name,
        path: n.file_path,
        start_line: n.start_line,
        end_line: n.end_line,
        start_column: n.start_column,
        end_column: n.end_column,
    }
}
