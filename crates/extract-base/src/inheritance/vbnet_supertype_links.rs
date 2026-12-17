//! VB.NET supertypes are statements in the type's body, not header clauses (4fdda779 tree-sitter.ts:8237-8262).

use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use shared_text::is_js_whitespace;
use crate::syntax::strip_vb_type_args;

/// `(name, kind, position)` for each type an `Inherits` (extends) or `Implements` (implements) statement names:
/// generic arguments dropped and a dotted path reduced to its last segment (`API.Base.UserDataBase` is
/// `UserDataBase`). Any other child names none.
pub fn vbnet_supertype_links<'tree>(child: Node<'tree>, source: &WalkSource<'_>) -> Vec<(String, EdgeKind, Node<'tree>)> {
    let kind = match child.kind() {
        "inherits_statement" => EdgeKind::Extends,
        "implements_statement" => EdgeKind::Implements,
        _ => return Vec::new(),
    };
    let mut cursor = child.walk();
    child
        .named_children(&mut cursor)
        .filter(|r| {
            matches!(
                r.kind(),
                "simple_name" | "qualified_name" | "generic_name" | "global_qualified_name"
            )
        })
        .filter_map(|r| {
            let written = strip_vb_type_args(source.node_text(r));
            let last = written.rfind('.').map_or(written.as_str(), |at| &written[at + 1..]);
            let name = last.trim_matches(is_js_whitespace);
            (!name.is_empty()).then(|| (name.to_string(), kind, r))
        })
        .collect()
}
