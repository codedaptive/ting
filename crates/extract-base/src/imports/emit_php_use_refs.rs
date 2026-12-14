//! The `imports` ref of a single PHP `use Foo\Bar\Baz;` (f2b04c92 tree-sitter.ts:5107-5120).

use crate::imports::push_php_use_ref;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// Reads the statement's direct `namespace_use_clause` only: a grouped `use Foo\{A, B}` keeps its clauses under a
/// group and links each where its import node is made.
pub(crate) fn emit_php_use_refs(ctx: &mut NativeWalker, node: Node) {
    let mut cursor = node.walk();
    let Some(clause) = node.named_children(&mut cursor).find(|c| c.kind() == "namespace_use_clause") else {
        return;
    };
    let mut inner = clause.walk();
    let children: Vec<Node> = clause.named_children(&mut inner).collect();
    let name = children
        .iter()
        .find(|c| c.kind() == "qualified_name")
        .or_else(|| children.iter().find(|c| c.kind() == "name"));
    if let Some(name) = name {
        let fqn = ctx.walk_source().node_text(*name).to_string();
        push_php_use_ref(ctx, &fqn, node);
    }
}

use extract_base_context::Walker as _;
