//! extractBareCall, fork 4fdda779 languages/dart.ts:788-835.

use super::dart_callee::dart_callee;
use crate::syntax::named_child_of_kind;
use super::navigation::is_dart_call_selector;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use crate::syntax::{dart_misparsed_generic_call, dart_prev_named};

/// Dart has no call node: a call is a name followed by a selector holding the arguments, named at that selector
/// (past comments: `box.grow /* by */ (3)` calls `box.grow`). A generic call the grammar read as two comparisons is
/// named at its `<`. `new T()`, `const T.named()` and `T<A>.named(…)` name their type and constructor.
pub(super) fn dart_bare_call(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let text = |n: Node| source.node_text(n);
    let constructor = |type_id: Option<Node>| {
        let type_id = text(type_id?);
        Some(match named_child_of_kind(node, "identifier") {
            Some(name) => format!("{type_id}.{}", text(name)),
            None => type_id.to_string(),
        })
    };
    match node.kind() {
        "selector" if is_dart_call_selector(node) => dart_callee(dart_prev_named(node)?, source),
        "relational_operator" => dart_callee(dart_misparsed_generic_call(node, source)?.0, source),
        "new_expression" => named_child_of_kind(node, "type_identifier").map(|t| text(t).to_string()),
        "const_object_expression" => constructor(named_child_of_kind(node, "type_identifier")),
        // An import prefix (`p.X<T>.named`) is a type_identifier too, so the type is the last one.
        "constructor_invocation" => constructor(
            node.named_children(&mut node.walk())
                .filter(|c| c.kind() == "type_identifier")
                .last(),
        ),
        _ => None,
    }
}
