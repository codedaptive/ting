use shared_model::Node;
use shared_model::NodeKind;

/// Port of grep-core.ts `ENCLOSING_SQL`: columns rank line-containing nodes, never filter them.
pub fn enclosing_node(nodes: &[Node], line: u32, column: Option<u32>) -> Option<&Node> {
    let contains_column = |node: &Node| {
        column.is_none_or(|c| {
            (node.start_line < line || node.start_column <= c)
                && (node.end_line > line
                    || node.end_column > c
                    || (node.end_column == 0 && node.end_line > node.start_line))
        })
    };
    nodes
        .iter()
        .filter(|node| {
            node.start_line <= line
                && node.end_line >= line
                && !matches!(
                    node.kind,
                    NodeKind::File
                        | NodeKind::Import
                        | NodeKind::Export
                        | NodeKind::Parameter
                        | NodeKind::EnumMember
                        | NodeKind::Route
                )
        })
        .min_by(|a, b| {
            contains_column(b)
                .cmp(&contains_column(a))
                .then_with(|| b.start_line.cmp(&a.start_line))
                .then_with(|| a.end_line.cmp(&b.end_line))
                .then_with(|| {
                    column
                        .map(|_| b.start_column.cmp(&a.start_column))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| {
                    column
                        .map(|_| a.end_column.cmp(&b.end_column))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| a.id.cmp(&b.id))
        })
}
