//! Earlier if-exits and Swift guards constrain the following statements in the same lexical block.
use crate::{branch_always_exits, branch_if_parts, BranchGuard};
use tree_sitter::Node;
pub(crate) fn branch_early_guards(
    parent: Node<'_>,
    child: Node<'_>,
    source: &str,
    language: &str,
) -> Vec<BranchGuard> {
    let mut cursor = parent.walk();
    let before = parent.named_children(&mut cursor).take_while(|n| n.id() != child.id()).collect::<Vec<_>>();
    before
        .into_iter()
        .rev()
        .filter_map(|node| {
            let (text, body, has_else) = branch_if_parts(node, source, language)?;
            if text.is_empty() {
                return None;
            }
            if language == "swift" && node.kind() == "guard_statement" {
                return Some(BranchGuard { text, negated: false });
            }
            (!has_else && body.is_some_and(|n| branch_always_exits(n, source, language)))
                .then_some(BranchGuard { text, negated: true })
        })
        .collect()
}
