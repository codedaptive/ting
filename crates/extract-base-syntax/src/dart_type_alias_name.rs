//! dartTypeAliasName, fork 4fdda779 languages/dart.ts:46-60.

use ::tree_sitter::Node;

/// The name a typedef declares. `type_alias` has no fields, and the legacy form writes its return type first
/// (`typedef Report LegacyMaker(int n);`), so the name is the last `type_identifier` before the `=`, the type
/// parameters or the parameter list.
pub fn dart_type_alias_name(node: Node) -> Option<Node> {
    node.children(&mut node.walk())
        .take_while(|c| !matches!(c.kind(), "=" | "type_parameters" | "formal_parameter_list"))
        .filter(|c| c.kind() == "type_identifier")
        .last()
}
