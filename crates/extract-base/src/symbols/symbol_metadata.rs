//! Metadata defaults differ by semantic kind: absent flags never become false on every symbol.

use extract_base_context::Walker as _;
use crate::symbols::docstring_for;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::positions::WalkSource;

pub fn symbol_metadata(node: Node, kind: NodeKind, ctx: &NativeWalker) -> NodeExtra {
    let hooks = ctx.extractor.metadata();
    let callable = matches!(kind, NodeKind::Function | NodeKind::Method);
    let member = matches!(kind, NodeKind::Property | NodeKind::Field);
    let variable = matches!(kind, NodeKind::Constant | NodeKind::Variable);
    // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
    let source = WalkSource {
        text: if ctx.extractor.options().signature_as_written {
            ctx.source_as_written
        } else {
            ctx.source
        },
        layer: ctx.layer,
    };
    NodeExtra {
        docstring: docstring_for(node, ctx),
        signature: if callable { hooks.signature(node, &source) } else { None },
        // The fork's interface path omits visibility even when mapped to a trait
        // (4fdda779 tree-sitter.ts:2934-2946); class-path traits still read their visibility hook.
        visibility: if matches!(kind, NodeKind::Interface | NodeKind::TypeAlias)
            || ctx.extractor.interface_types().contains(&node.kind())
        {
            None
        } else {
            hooks.visibility_in(node, &ctx.walk_source())
        },
        is_exported: match kind {
            NodeKind::Method if !ctx.extractor.options().methods_are_top_level => None,
            NodeKind::Field | NodeKind::Property => None,
            _ if variable => Some(hooks.is_exported(node, &ctx.walk_source()).unwrap_or(false)),
            _ => hooks.is_exported(node, &ctx.walk_source()),
        },
        is_async: if callable {
            hooks.is_async_in(node, &ctx.walk_source())
        } else {
            None
        },
        is_static: if member {
            Some(hooks.is_static_in(node, &ctx.walk_source()).unwrap_or(false))
        } else if callable {
            hooks.is_static_in(node, &ctx.walk_source())
        } else {
            None
        },
        is_abstract: if kind == NodeKind::Method && hooks.is_abstract_in(node, &ctx.walk_source()) {
            Some(true)
        } else {
            None
        },
        return_type: if callable {
            hooks.return_type(node, &ctx.walk_source())
        } else {
            None
        },
        decorators: hooks.decorators(node, &ctx.walk_source()),
        type_parameters: hooks.type_parameters(node, &ctx.walk_source()),
        ..NodeExtra::default()
    }
}
