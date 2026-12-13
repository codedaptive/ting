//! `class_member_around`: the class member a call is made in, and its class.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;
use shared_model::NodeKind;

/// How many arrow functions deep a call may sit in its member (fork `js-super-calls.ts:71`).
const MAX_ARROW_DEPTH: usize = 4;

/// The node `node` is declared in, by its qualified name, in its file and around its lines, of a kind `accept` takes
/// (fork `ownerOf`, `js-super-calls.ts:81-87`).
fn owner_of(node: &Node, ctx: &dyn ResolutionContext, accept: fn(NodeKind) -> bool) -> Option<Node> {
    let cut = node.qualified_name.rfind("::").filter(|&at| at > 0)?;
    ctx.get_nodes_by_qualified_name(&node.qualified_name[..cut]).into_iter().find(|n| {
        accept(n.kind) && n.file_path == node.file_path && n.start_line <= node.start_line && n.end_line >= node.end_line
    })
}

/// The class member a call made in `caller` belongs to, and its class (fork `classMemberAround`,
/// `js-super-calls.ts:62-79`): the caller itself when it is a method or a property of a class, or the member an arrow
/// function nested in it is written in (`run() { const go = () => super.run(); }`), whose `super` is the member's. A
/// `function` cannot use `super`, so a function node named under a member is an arrow function.
pub(crate) fn class_member_around(caller: Node, ctx: &dyn ResolutionContext) -> Option<(Node, Node)> {
    let mut member = caller;
    for _ in 0..MAX_ARROW_DEPTH {
        if member.kind != NodeKind::Function {
            break;
        }
        member = owner_of(&member, ctx, |k| matches!(k, NodeKind::Function | NodeKind::Method | NodeKind::Property))?;
    }
    if !matches!(member.kind, NodeKind::Method | NodeKind::Property) {
        return None;
    }
    let cls = owner_of(&member, ctx, |k| k == NodeKind::Class)?;
    Some((member, cls))
}
