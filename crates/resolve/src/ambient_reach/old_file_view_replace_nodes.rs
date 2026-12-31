use super::old_file_view::OldFileView;
use ::shared::Node;

impl OldFileView<'_> {
    pub(super) fn replace_nodes(
        &self,
        mut nodes: Vec<Node>,
        matches: impl Fn(&Node) -> bool,
    ) -> Vec<Node> {
        nodes.retain(|node| node.file_path != self.path);
        nodes.extend(self.before.iter().filter(|node| matches(node)).cloned());
        nodes
    }
}
