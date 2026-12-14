//! TS/JS defaults execute with the callable scope, before its body; binding names and types do not.

use extract_base_context::Walker as _;
use crate::context::NativeWalker;
use ::shared_model::Language;
use ::tree_sitter::Node;

impl NativeWalker<'_> {
    pub(crate) fn visit_parameter_defaults(&mut self, node: Node, body: Option<Node>) {
        let Some(body) = body else { return };
        if !matches!(
            self.extractor.language(),
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
        ) {
            return;
        }
        // Field declarations hold the function whose parameters actually execute.
        let owner = match node.kind() {
            "public_field_definition" | "field_definition" => body.parent(),
            _ => Some(node),
        };
        if let Some(params) = owner.and_then(|n| n.child_by_field_name("parameters")) {
            visit_pattern_defaults(self, params);
        }
    }
}

fn visit_pattern_defaults(ctx: &mut NativeWalker, node: Node) {
    stack_guard!();
    let (pattern, value) = match node.kind() {
        "formal_parameters" | "object_pattern" | "array_pattern" | "rest_pattern" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                visit_pattern_defaults(ctx, child);
            }
            return;
        }
        "required_parameter" | "optional_parameter" => ("pattern", Some("value")),
        "assignment_pattern" | "object_assignment_pattern" => ("left", Some("right")),
        "pair_pattern" => {
            if let Some(key) = node
                .child_by_field_name("key")
                .filter(|n| n.kind() == "computed_property_name")
            {
                ctx.visit_function_body(key, "");
            }
            ("value", None)
        }
        _ => return,
    };
    if let Some(pattern) = node.child_by_field_name(pattern) {
        visit_pattern_defaults(ctx, pattern);
    }
    if let Some(value) = value.and_then(|field| node.child_by_field_name(field)) {
        ctx.visit_function_body(value, "");
    }
}
