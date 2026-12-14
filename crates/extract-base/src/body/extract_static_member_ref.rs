//! Static-member and value reads, `Enum.value`, `Type.CONST`, `Foo::BAR` (f2b04c92 tree-sitter.ts:6737-6845).

use extract_base_context::Walker as _;
use crate::body::rust_static_receiver;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::receivers::peel_swift_call_wrappers;
use crate::syntax::{dart_misparsed_generic_call, dart_receiver_of};

/// Member-value reads need their own references because the body walker also links calls. Emits a `references`
/// ref to the capitalized receiver where it is written, in the languages whose types are capitalized by
/// convention. An access that is a call's callee is skipped: the call is already linked. `parent` is the walk's
/// parent, absent at a body's root.
pub fn extract_static_member_ref(ctx: &mut NativeWalker, node: Node, parent: Option<Node>) {
    use ::shared_model::language::Language::*;
    let language = ctx.extractor.language();
    if !matches!(language, Java | Csharp | Kotlin | Swift | Scala | Dart | Php | Cpp | Rust)
        || ctx.node_stack.last().is_none_or(|id| id.is_empty())
    {
        return;
    }
    let receiver = match language {
        Dart => dart_static_receiver(ctx, node, parent),
        Rust => rust_static_receiver(ctx, node, parent),
        _ => member_access_receiver(ctx, node, language),
    };
    if let Some((name, at)) = receiver.filter(|(name, _)| is_capitalized_name(name)) {
        ctx.add_ref(name, EdgeKind::References, at);
    }
}

/// Dart splits a member access into an identifier and a sibling `selector`: a value-read selector (no
/// `argument_part`) reads its receiver's member, unless the receiver is a type argument of a misparsed generic call.
fn dart_static_receiver<'tree>(ctx: &NativeWalker, node: Node<'tree>, parent: Option<Node>) -> Option<(String, Node<'tree>)> {
    let mut cursor = node.walk();
    if node.kind() != "selector" || node.named_children(&mut cursor).any(|c| c.kind() == "argument_part") {
        return None;
    }
    let receiver = dart_receiver_of(node).filter(|r| r.kind() == "identifier")?;
    let before = parent
        .filter(|p| p.kind() == "relational_expression")
        .and_then(|_| receiver.prev_named_sibling())
        .filter(|b| b.kind() == "relational_operator");
    if before.is_some_and(|b| dart_misparsed_generic_call(b, &ctx.walk_source()).is_some()) {
        return None;
    }
    Some((ctx.walk_source().node_text(receiver).to_string(), receiver))
}

/// The simple receiver of a member access node (`Type.X`), skipping the callee of a call. Swift binds a prefix
/// operator to the head (`!Config.shared.isOn` is `(!Config).shared.isOn`).
fn member_access_receiver<'tree>(ctx: &NativeWalker, node: Node<'tree>, language: Language) -> Option<(String, Node<'tree>)> {
    let member_access = matches!(
        node.kind(),
        "field_access"
            | "member_access_expression"
            | "navigation_expression"
            | "field_expression"
            | "class_constant_access_expression"
            | "scoped_property_access_expression"
            | "qualified_identifier"
    );
    if !member_access {
        return None;
    }
    if let Some(parent) = node.parent().filter(|p| ctx.extractor.call_types().contains(&p.kind())) {
        let callee = parent
            .child_by_field_name("function")
            .or_else(|| parent.child_by_field_name("method"))
            .or_else(|| parent.named_child(0));
        if callee.is_some_and(|c| ctx.layer.start_byte(c) == ctx.layer.start_byte(node)) {
            return None;
        }
    }
    let raw = node
        .child_by_field_name("object")
        .or_else(|| node.child_by_field_name("expression"))
        .or_else(|| node.child_by_field_name("scope"))
        .or_else(|| node.named_child(0))?;
    let receiver = match language {
        Language::Swift => peel_swift_call_wrappers(raw, &ctx.walk_source()),
        _ => raw,
    };
    matches!(
        receiver.kind(),
        "identifier" | "type_identifier" | "simple_identifier" | "name" | "scoped_type_identifier"
    )
    .then(|| (ctx.walk_source().node_text(receiver).to_string(), receiver))
}

/// `/^[A-Z][A-Za-z0-9_]*$/`.
fn is_capitalized_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_uppercase()) && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
