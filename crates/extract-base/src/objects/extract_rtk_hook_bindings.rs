//! Only shorthand RTK hook-convention bindings become generated functions.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};

pub fn extract_rtk_hook_bindings(ctx: &mut NativeWalker, pattern: Node, exported: bool) {
    for binding in pattern
        .named_children(&mut pattern.walk())
        .filter(|n| n.kind() == "shorthand_property_identifier_pattern")
    {
        let name = ctx.walk_source().node_text(binding);
        if !regex::Regex::new(r"^use[A-Z][A-Za-z0-9]*(?:Query|Mutation)$").is_ok_and(|re| re.is_match(name)) {
            continue;
        }
        ctx.create_node(
            NodeKind::Function,
            name,
            binding,
            NodeExtra {
                is_exported: Some(exported),
                signature: Some("= RTK Query generated hook".to_string()),
                ..Default::default()
            },
        );
    }
}
