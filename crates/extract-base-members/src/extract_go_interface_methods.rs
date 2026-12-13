//! Go interface methods are contained contracts with method-owned signature references.

use ::shared::NodeKind;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, NodeExtra};
use extract_base_positions::WalkSource;
use extract_base_types::extract_go_type_refs;

pub(crate) fn extract_go_interface_methods(ctx: &mut ExtractorContext, interface: Node, owner: &str, declaration: Node) {
    let stack = ctx.node_stack.clone();
    ctx.push_scope(owner.to_string());
    for method in interface
        .named_children(&mut interface.walk())
        .filter(|n| matches!(n.kind(), "method_elem" | "method_spec"))
    {
        let Some(name) = method.child_by_field_name("name").or_else(|| method.named_child(0)) else {
            continue;
        };
        let name = ctx.walk_source().node_text(name);
        if name.is_empty() {
            continue;
        }
        // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
        let source = WalkSource {
            text: if ctx.extractor.options().signature_as_written {
                ctx.source_as_written
            } else {
                ctx.source
            },
            layer: ctx.layer,
        };
        let Some(index) = ctx.create_node(
            NodeKind::Method,
            name,
            method,
            NodeExtra {
                signature: ctx.extractor.metadata().signature(method, &source),
                ..Default::default()
            },
        ) else {
            continue;
        };
        let id = ctx.result.nodes[index].id.clone();
        for field in ["parameters", "result"] {
            if let Some(ty) = method.child_by_field_name(field) {
                extract_go_type_refs(ctx, ty, declaration, &id, false);
            }
        }
    }
    ctx.node_stack = stack;
}
