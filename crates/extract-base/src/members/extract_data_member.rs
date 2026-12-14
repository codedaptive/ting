//! Member forms return only the executable roots their owner actually walked.

use extract_base_context::Walker as _;
use crate::members::{extract_field, extract_property, extract_target_typed_new, property_bodies};
use ::tree_sitter::Node;
use crate::context::{DispatchOutcome, NativeWalker, MemberForm, WalkedSyntaxIds};

pub fn extract_data_member(ctx: &mut NativeWalker, node: Node, form: MemberForm) -> DispatchOutcome {
    if matches!(form, MemberForm::FieldDeclaration) {
        return DispatchOutcome::StopAfterCapture {
            walked: extract_field(ctx, node),
        };
    }
    let mut walked = WalkedSyntaxIds::new();
    if let Some(index) = extract_property(ctx, node) {
        let bodies = if matches!(form, MemberForm::MethodClassifiedProperty) {
            node.child_by_field_name("value").into_iter().collect()
        } else {
            property_bodies(ctx, node)
        };
        let stack = ctx.node_stack.clone();
        ctx.push_scope(ctx.result.nodes[index].id.clone());
        for body in bodies {
            if matches!(form, MemberForm::PropertyDeclaration) {
                extract_target_typed_new(ctx, Some(body), node.child_by_field_name("type"));
            }
            walked.insert(body.id());
            ctx.visit_function_body(body, "");
        }
        ctx.node_stack = stack;
    }
    DispatchOutcome::StopAfterCapture { walked }
}
