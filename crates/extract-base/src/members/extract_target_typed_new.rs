//! A C# root new() initializer instantiates its declared member type, not its child expressions.

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

pub(crate) fn extract_target_typed_new(ctx: &mut NativeWalker, value: Option<Node>, declared_type: Option<Node>) {
    if ctx.extractor.language() != Language::Csharp {
        return;
    }
    let Some(value) = value.filter(|n| n.kind() == "implicit_object_creation_expression") else {
        return;
    };
    let mut ty = declared_type;
    while let Some(node) = ty {
        ty = match node.kind() {
            "identifier" => {
                ctx.add_ref(ctx.walk_source().node_text(node).to_string(), EdgeKind::Instantiates, value);
                return;
            }
            "generic_name" => node.named_children(&mut node.walk()).find(|n| n.kind() == "identifier"),
            "qualified_name" | "alias_qualified_name" => node.child_by_field_name("name"),
            "nullable_type" => node.child_by_field_name("type"),
            _ => None,
        };
    }
}
