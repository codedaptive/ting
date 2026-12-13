//! A VB.NET value read or write through a receiver is a use of the member (4fdda779 tree-sitter.ts:6946-6988,
//! extractVbMemberRead).

use super::{is_vb_non_type_receiver, is_vb_split_new, vb_receiver_path, vb_with_target, VbnetExtractor};
use ::extract_base::tree_sitter::LanguageExtractor;
use ::tree_sitter::Node;
use ::extract_base::tree_sitter::WalkSource;

/// `AppSession.SessionId`, `x.Normal = 3`, `Me._h.Title`, `.Value` in a `With x` block (`x.Value`), `.Switch` in
/// `New BoolParam With {.Switch = 1}` (`{BoolParam}.Switch`): one `references` name carrying the member with its
/// receiver as a path, positioned at `node`. The resolver decides what the receiver is. None for a receiver no
/// path names, a .NET or built-in receiver, and the callee of a call, which the call extractor links. `parent` is
/// the walk's parent, absent at a body's root.
pub(crate) fn vbnet_member_read<'tree>(
    node: Node<'tree>,
    parent: Option<Node<'tree>>,
    source: &WalkSource<'_>,
) -> Option<(String, Node<'tree>)> {
    let parent = parent.or_else(|| node.parent());
    let (member, receiver) = match node.kind() {
        "member_access_expression" => {
            let object = node.child_by_field_name("object").filter(|o| !is_vb_split_new(*o));
            (node.child_by_field_name("member"), object.and_then(|o| vb_receiver_path(o, source)))
        }
        "with_member_access_expression" => {
            (node.named_child(0), vb_with_target(node, source).and_then(|t| vb_receiver_path(t, source)))
        }
        "member_initializer" => {
            let creation = parent.and_then(|p| p.parent()).filter(|c| c.kind() == "object_creation_expression");
            (node.child_by_field_name("name"), creation.and_then(|c| vb_receiver_path(c, source)))
        }
        _ => return None,
    };
    let member = member.filter(|m| m.kind() == "identifier")?;
    let receiver = receiver.filter(|r| !is_vb_non_type_receiver(r))?;
    if node.kind() != "member_initializer" && parent.is_some_and(|p| is_callee_of(node, p, source)) {
        return None;
    }
    Some((format!("{receiver}.{}", source.node_text(member)), node))
}

/// Whether `node` is the callee of `parent`, a call: its `function` or `method`, else its first named child.
fn is_callee_of(node: Node, parent: Node, source: &WalkSource<'_>) -> bool {
    if !VbnetExtractor.call_types().contains(&parent.kind()) {
        return false;
    }
    let callee = parent
        .child_by_field_name("function")
        .or_else(|| parent.child_by_field_name("method"))
        .or_else(|| parent.named_child(0));
    callee.is_some_and(|c| source.start_byte(c) == source.start_byte(node))
}
