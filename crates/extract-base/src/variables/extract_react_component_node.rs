//! The component node of a wrapper-declared React component and the code it owns
//! (f2b04c92 tree-sitter.ts:2549-2680).

use extract_base_context::Walker as _;
use crate::variables::{is_styled_tag, REACT_COMPONENT_HOCS};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{ExtractedNodeIndex, NativeWalker, NodeExtra};

/// Named by and spanning the declarator. An inline render function's body is walked under the component;
/// without one the wrapper itself is walked, its library chain and wrapped component excluded.
pub(crate) fn extract_react_component_node(
    ctx: &mut NativeWalker,
    name: &str,
    declarator: Node,
    inner: Option<Node>,
    extra: NodeExtra,
) -> Option<ExtractedNodeIndex> {
    let index = ctx.create_node(NodeKind::Component, name, declarator, extra)?;
    ctx.push_scope(ctx.result.nodes[index].id.clone());
    match inner {
        Some(inner) => walk_render_function(ctx, inner),
        None => {
            if let Some(value) = declarator.child_by_field_name("value") {
                walk_component_wrapper(ctx, value);
            }
        }
    }
    ctx.pop_scope();
    Some(index)
}

fn walk_render_function(ctx: &mut NativeWalker, function: Node) {
    let body = ctx
        .extractor
        .hooks()
        .resolve_body(function, ctx.extractor.body_field())
        .or_else(|| function.child_by_field_name(ctx.extractor.body_field()));
    ctx.visit_parameter_defaults(function, body);
    if let Some(body) = body {
        ctx.visit_function_body(body, "");
    }
}

/// Templates, `.attrs()` arguments, style functions and a `memo` comparator are the component's code; the
/// `styled`/`memo` chain names no project code, a type argument read as comparisons is a type, and the
/// wrapped component is rendered, not passed as a value.
fn walk_component_wrapper(ctx: &mut NativeWalker, link: Node) {
    match link.kind() {
        "binary_expression" => {
            let end = |field: &str| {
                let mut operand = Some(link);
                while let Some(next) = operand.filter(|n| n.kind() == "binary_expression") {
                    operand = next.child_by_field_name(field);
                }
                operand
            };
            if let Some(tag) = end("left") {
                walk_component_wrapper(ctx, tag);
            }
            if let Some(template) = end("right") {
                ctx.visit_function_body(template, "");
            }
        }
        "call_expression" => walk_wrapper_call(ctx, link),
        "member_expression" | "subscript_expression" => {
            if let Some(object) = link.child_by_field_name("object") {
                walk_component_wrapper(ctx, object);
            }
        }
        "non_null_expression" | "parenthesized_expression" | "instantiation_expression" => {
            if let Some(inner) = link.child_by_field_name("function").or_else(|| link.named_child(0)) {
                walk_component_wrapper(ctx, inner);
            }
        }
        _ => {}
    }
}

fn walk_wrapper_call(ctx: &mut NativeWalker, call: Node) {
    let callee = call.child_by_field_name("function");
    if let Some(callee) = callee {
        walk_component_wrapper(ctx, callee);
    }
    let Some(args) = call.child_by_field_name("arguments") else {
        return;
    };
    // A tagged template's argument is its template: the styles.
    if args.kind() != "arguments" {
        ctx.visit_function_body(args, "");
        return;
    }
    let callee_text = callee.map_or("", |c| ctx.walk_source().node_text(c));
    let root = callee_text == "styled" || REACT_COMPONENT_HOCS.contains(&callee_text);
    let base = args
        .named_child(0)
        .filter(|first| root && matches!(first.kind(), "identifier" | "member_expression"));
    let mut cursor = args.walk();
    let arguments: Vec<Node> = args.named_children(&mut cursor).collect();
    for (i, arg) in arguments.into_iter().enumerate() {
        if base.is_some_and(|b| ctx.layer.start_byte(b) == ctx.layer.start_byte(arg)) {
            continue;
        }
        if root && i == 0 && arg.kind() == "call_expression" && is_component_wrapper_call(ctx, arg) {
            walk_component_wrapper(ctx, arg);
        } else if matches!(arg.kind(), "arrow_function" | "function_expression") {
            walk_render_function(ctx, arg);
        } else {
            ctx.visit_function_body(arg, "");
        }
    }
    ctx.capture_wrapper_argument_refs(args, base);
}

fn is_component_wrapper_call(ctx: &NativeWalker, call: Node) -> bool {
    call.child_by_field_name("function").is_some_and(|callee| {
        let text = ctx.walk_source().node_text(callee);
        is_styled_tag(text) || REACT_COMPONENT_HOCS.contains(&text)
    })
}
