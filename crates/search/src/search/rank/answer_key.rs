use ::shared::Node;

pub(super) fn answer_key(node: &Node) -> impl Ord + '_ {
    (
        &node.file_path,
        node.start_line,
        &node.name,
        node.kind,
        &node.qualified_name,
        node.start_column,
        node.end_line,
        node.end_column,
        node.language,
    )
}
