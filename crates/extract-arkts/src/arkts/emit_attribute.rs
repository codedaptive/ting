//! One chained UI attribute, fork 4fdda779 tree-sitter.ts:5777-5787 (emitAttr) and 5788-5807 (emitThisHandlers).

use extract_base_context::ExtractorContext;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

/// A call ref to `.` + the attribute's name at the name. An event attribute (`on` and a capital, `onClick`) also
/// calls each bare `this.handler` among `args`: a method reference has no call parens, so nothing else records it.
pub(crate) fn emit_attribute(name: Node, args: Option<Node>, ctx: &mut ExtractorContext) {
    let text = ctx.walk_source().node_text(name);
    if text.is_empty() {
        return;
    }
    ctx.add_ref(format!(".{text}"), EdgeKind::Calls, name);
    let is_event = text.strip_prefix("on").and_then(|rest| rest.chars().next()).is_some_and(|c| c.is_ascii_uppercase());
    let Some(args) = args.filter(|_| is_event) else {
        return;
    };
    for arg in args.named_children(&mut args.walk()) {
        if arg.kind() != "member_expression" {
            continue;
        }
        let on_this = arg.child_by_field_name("object").is_some_and(|object| object.kind() == "this");
        if let Some(handler) = arg.child_by_field_name("property").filter(|_| on_this) {
            let handler = ctx.walk_source().node_text(handler).to_string();
            ctx.add_ref(handler, EdgeKind::Calls, arg);
        }
    }
}
