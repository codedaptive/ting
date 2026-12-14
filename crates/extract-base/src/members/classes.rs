use extract_base_context::Walker as _;
use crate::members::extract_enum_members;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::{ExtractedNodeIndex, NativeWalker};
use crate::positions::WalkSource;

/// The source from the class to its body, trailing blanks removed.
pub(crate) fn class_expression_head(source: &WalkSource<'_>, node: Node, body: Node) -> String {
    source.text[source.start_byte(node)..source.start_byte(body)]
        .trim_end_matches([' ', '\t', '\r', '\n'])
        .to_string()
}

/// The TS/JS family and ArkTS: there a `class` is a class only when named, never exported by its own name,
/// and its head is its signature.
pub const CLASS_EXPRESSION_LANGUAGES: [Language; 5] = [
    Language::Typescript,
    Language::Tsx,
    Language::Javascript,
    Language::Jsx,
    Language::Arkts,
];

/// The node ends at the `}` that closes its body, not where error recovery ended it, and the body is opened
/// as a class scope for `visit_in_cpp_brace_scope`. No-op outside brace scopes or for an unmatched brace.
pub(crate) fn open_cpp_body_scope(ctx: &mut NativeWalker, index: ExtractedNodeIndex, body: Option<Node>) {
    let (Some(state), Some(body)) = (ctx.cpp_brace.as_mut(), body) else {
        return;
    };
    let open = state.utf16_at.get(ctx.state.layer.start_byte(body)).copied().unwrap_or_default();
    let Some(close) = state.scopes.close_of(open) else {
        return;
    };
    let node = &mut ctx.state.result.nodes[index];
    (node.end_line, node.end_column) = state.scopes.position_of(close + 1);
    if state.class_scopes.add(open, close, node.id.clone()) {
        state.class_scope_ids.insert(node.id.clone());
    }
}

/// A Java or Kotlin constant with a `class_body` of its own (`PLUS { int apply() {…} }`) declares those
/// members under the constant, the first member the entry created.
pub(crate) fn walk_enum_body(ctx: &mut NativeWalker, body: Node) {
    let member_types = ctx.extractor.enum_member_types();
    let mut cursor = body.walk();
    for child in body.named_children(&mut cursor) {
        if !member_types.contains(&child.kind()) {
            ctx.visit_node(child);
            continue;
        }
        let Some(member) = extract_enum_members(ctx, child) else {
            continue;
        };
        let mut entry_cursor = child.walk();
        let entry_body = child.named_children(&mut entry_cursor).find(|c| c.kind() == "class_body");
        if let Some(entry_body) = entry_body {
            ctx.push_scope(ctx.state.result.nodes[member].id.clone());
            ctx.visit_named_children(entry_body);
            ctx.pop_scope();
        }
    }
}
