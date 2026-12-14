//! Callable, class-like and alias rungs of the declaration ladder, in source priority.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{DispatchOutcome, NativeWalker, MemberForm};
use crate::members::{extract_data_member, extract_structure, extract_type_alias, CLASS_EXPRESSION_LANGUAGES};
use crate::symbols::extract_callable;

/// Bodiless signatures that only count as methods where a type declares them (tree-sitter.ts:75).
const SIGNATURE_METHOD_NODE_TYPES: [&str; 2] = ["method_signature", "abstract_method_signature"];

/// `None` when no callable, class-like or alias rung claims `node`.
pub(crate) fn dispatch_type_declaration(ctx: &mut NativeWalker, node: Node) -> Option<DispatchOutcome> {
    let e = ctx.extractor;
    let kind = node.kind();
    if e.function_types().contains(&kind) {
        let callable = if ctx.inside_class() && e.method_types().contains(&kind) {
            NodeKind::Method
        } else {
            NodeKind::Function
        };
        extract_callable(ctx, node, callable, None);
        return Some(DispatchOutcome::Stop);
    }
    if kind == "function_signature" && e.hooks().is_ambient_function(node, ctx.file_path) {
        extract_callable(ctx, node, NodeKind::Function, None);
        return Some(DispatchOutcome::Stop);
    }
    let anonymous_expression =
        kind == "class" && CLASS_EXPRESSION_LANGUAGES.contains(&e.language()) && node.child_by_field_name("name").is_none();
    if e.class_types().contains(&kind) && !anonymous_expression {
        extract_structure(ctx, node, e.hooks().classify_class(node));
        return Some(DispatchOutcome::Stop);
    }
    if e.options().extra_class_types.contains(&kind) {
        extract_structure(ctx, node, NodeKind::Class);
        return Some(DispatchOutcome::Stop);
    }
    if e.method_types().contains(&kind) && signature_counts_as_method(ctx, kind) {
        return Some(match e.hooks().classify_method_in(node, &ctx.walk_source()) {
            // Not a method: data-member initializers still walk under the enclosing class.
            None => DispatchOutcome::ContinueChildren,
            Some(NodeKind::Property) => extract_data_member(ctx, node, MemberForm::MethodClassifiedProperty),
            Some(_) => {
                extract_callable(ctx, node, NodeKind::Method, None);
                DispatchOutcome::Stop
            }
        });
    }
    let aggregate = [
        (e.interface_types(), e.options().interface_kind.unwrap_or(NodeKind::Interface)),
        (e.struct_types(), NodeKind::Struct),
        (e.union_types(), NodeKind::Union),
        (e.enum_types(), NodeKind::Enum),
    ]
    .into_iter()
    .find_map(|(types, mapped)| types.contains(&kind).then_some(mapped));
    if let Some(mapped) = aggregate {
        extract_structure(ctx, node, mapped);
        return Some(DispatchOutcome::Stop);
    }
    if e.type_alias_types().contains(&kind) {
        return Some(if extract_type_alias(ctx, node) {
            DispatchOutcome::Stop
        } else {
            DispatchOutcome::ContinueChildren
        });
    }
    None
}

/// A TS/JS or ArkTS bodiless signature outside a type would mint a phantom method.
fn signature_counts_as_method(ctx: &NativeWalker, kind: &str) -> bool {
    let ts_family = CLASS_EXPRESSION_LANGUAGES.contains(&ctx.extractor.language());
    !ts_family || !SIGNATURE_METHOD_NODE_TYPES.contains(&kind) || ctx.inside_class()
}
