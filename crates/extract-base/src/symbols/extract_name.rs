//! Hook-first naming, then the configured field and identifier fallback; selected function expressions stay anonymous
//! (f2b04c92 tree-sitter.ts:113-215).

use extract_base_context::Walker as _;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// Dart signature kinds a `method_signature` wraps; the method's identifier sits inside one of them.
const DART_INNER_SIGNATURES: [&str; 5] = [
    "function_signature",
    "getter_signature",
    "setter_signature",
    "constructor_signature",
    "factory_constructor_signature",
];

pub fn extract_name(node: Node, ctx: &NativeWalker) -> String {
    let hooks = ctx.extractor.hooks();
    hooks.recover_mangled_name(raw_name(node, ctx))
}

fn raw_name(node: Node, ctx: &NativeWalker) -> String {
    if let Some(name) = ctx
        .extractor
        .hooks()
        .resolve_name(node, &ctx.walk_source())
        .filter(|s| !s.is_empty())
    {
        return name;
    }
    let text = |n: Node| ctx.walk_source().node_text(n).to_string();
    if let Some(name) = node.child_by_field_name(ctx.extractor.name_field()) {
        return field_name(name, ctx);
    }
    if node.kind() == "method_signature" {
        let mut cursor = node.walk();
        let inner = node
            .named_children(&mut cursor)
            .filter(|c| DART_INNER_SIGNATURES.contains(&c.kind()))
            .find_map(|signature| {
                let mut cursor = signature.walk();
                let found = signature.named_children(&mut cursor).find(|c| c.kind() == "identifier");
                found
            });
        if let Some(identifier) = inner {
            return text(identifier);
        }
    }
    // These skip the identifier fallback; callable extraction can instead name them from a binding.
    if matches!(node.kind(), "arrow_function" | "function_expression" | "generator_function") {
        return "<anonymous>".into();
    }
    let mut cursor = node.walk();
    let name = node
        .named_children(&mut cursor)
        .find(|n| matches!(n.kind(), "identifier" | "type_identifier" | "simple_identifier" | "constant"));
    name.map_or_else(|| "<anonymous>".into(), text)
}

/// The name a `nameField` child spells: C/C++ pointer and reference declarators unwrapped to the function,
/// a conversion operator as `operator <type>`, and a Lua dotted or method name as its trailing part.
fn field_name(name: Node, ctx: &NativeWalker) -> String {
    let text = |n: Node| ctx.walk_source().node_text(n).to_string();
    let mut resolved = name;
    while matches!(resolved.kind(), "pointer_declarator" | "reference_declarator") {
        // A reference_declarator has no `declarator` field, so its inner is its first named child.
        let Some(inner) = resolved.child_by_field_name("declarator").or_else(|| resolved.named_child(0)) else {
            break;
        };
        resolved = inner;
    }
    let trailing = match resolved.kind() {
        "operator_cast" => {
            return resolved.named_child(0).map_or_else(
                || text(resolved),
                |ty| format!("operator {}", ctx.walk_source().node_text(ty).trim()),
            )
        }
        "function_declarator" | "declarator" => {
            return text(
                resolved
                    .child_by_field_name("declarator")
                    .or_else(|| resolved.named_child(0))
                    .unwrap_or(resolved),
            )
        }
        "dot_index_expression" => resolved.child_by_field_name("field"),
        "method_index_expression" => resolved.child_by_field_name("method"),
        _ => None,
    };
    text(trailing.unwrap_or(resolved))
}
