//! dartInMisparsedGenericCall, fork 4fdda779 languages/dart.ts:255-277.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_syntax::dart_misparsed_generic_call;

/// Whether a member access (`.member` on `receiver`, followed by `next` under `parent`) belongs to a generic call
/// the grammar read as comparisons instead of reading a member: its callee (`ref.read` in `ref.read<Repo>(p)`,
/// after an `await` or `-` too) is called, and a prefixed type argument (`p.Repo` in `x.read<p.Repo>(y)`) names a type.
pub(super) fn dart_in_misparsed_generic_call(
    receiver: Node,
    next: Option<Node>,
    parent: Option<Node>,
    source: &WalkSource<'_>,
) -> bool {
    let misparsed = |op: Option<Node>| {
        op.is_some_and(|op| op.kind() == "relational_operator" && dart_misparsed_generic_call(op, source).is_some())
    };
    let mut after = next;
    let mut up = parent;
    while let Some(prefix) = up.filter(|u| after.is_none() && matches!(u.kind(), "unary_expression" | "await_expression")) {
        after = prefix.next_named_sibling();
        up = if after.is_some() { None } else { prefix.parent() };
    }
    if misparsed(after) {
        return true;
    }
    parent.is_some_and(|p| p.kind() == "relational_expression") && misparsed(receiver.prev_named_sibling())
}
