//! Stored Swift let/var declarations bind the first simple identifier; computed properties do not.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::docstring_for;
use crate::syntax::swift_property_info;

pub(crate) fn extract_swift_variable(ctx: &mut NativeWalker, node: Node) {
    let (name, is_let, computed) = swift_property_info(node, &ctx.walk_source());
    if computed {
        return;
    }
    let Some(name) = name else {
        return;
    };
    ctx.create_node(
        if is_let { NodeKind::Constant } else { NodeKind::Variable },
        &ctx.walk_source().node_text(name).to_string(),
        node,
        NodeExtra {
            docstring: docstring_for(node, ctx),
            is_exported: Some(
                ctx.extractor
                    .metadata()
                    .is_exported(node, &ctx.walk_source())
                    .unwrap_or(false),
            ),
            ..Default::default()
        },
    );
}
