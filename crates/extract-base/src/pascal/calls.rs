use extract_base_context::Walker as _;
use crate::pascal::{
    extract_pascal_receiver_calls, is_delphi_type_name, is_js_word, named_child_of_kind, push_pascal_chain_call,
    visit_pascal_block,
};
use ::shared_model::EdgeKind;
use ::source_model::pascal::is_pascal_system_name;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// A calls reference from the current scope, named `Name`, or through an `exprDot` as `pascal_dotted_callee`
/// names it. Not recorded: a `receiver_link` (a link inside another call's receiver chain) that only its bare
/// method name would name, and a bare system name in a `with` body, which may be the `with` object's member. The
/// calls in the callee's receiver and in the arguments follow.
pub(crate) fn extract_pascal_call(ctx: &mut NativeWalker, node: Node, receiver_link: bool) {
    if ctx.node_stack.is_empty() {
        return;
    }
    let Some(callee) = node.named_child(0) else {
        return;
    };
    let name = match callee.kind() {
        "exprDot" => pascal_dotted_callee(ctx, callee, node),
        "identifier" => ctx.walk_source().node_text(callee).to_string(),
        _ => String::new(),
    };
    let vague_link = receiver_link && callee.kind() == "exprDot" && !name.contains('.');
    let with_member = ctx.pascal.with_depth > 0 && callee.kind() == "identifier" && is_pascal_system_name(&name.to_lowercase());
    if !name.is_empty() && !vague_link && !with_member {
        ctx.add_ref(name, EdgeKind::Calls, node);
    }
    match callee.kind() {
        "exprDot" => extract_pascal_receiver_calls(ctx, callee.named_child(0), true),
        "identifier" => {}
        _ => extract_pascal_receiver_calls(ctx, Some(callee), true),
    }
    if let Some(args) = named_child_of_kind(node, "exprArgs") {
        visit_pascal_block(ctx, args, false);
    }
}

/// `TFoo.GetInstance().DoIt` for a call on a `TFoo`/`IFoo` factory's result (so resolution reads `DoIt`'s class
/// from what the factory returns), `Obj.Method` for a receiver of identifiers alone, and empty for any other
/// chain (`FPanel.Series().Clear(1)`, `TLog.Create.Write('x')`), which `push_pascal_chain_call` records link by
/// link at `call`.
pub(crate) fn pascal_dotted_callee(ctx: &mut NativeWalker, dot: Node, call: Node) -> String {
    let source = ctx.walk_source();
    let mut cursor = dot.walk();
    let ids: Vec<Node> = dot.named_children(&mut cursor).filter(|c| c.kind() == "identifier").collect();
    let method = ids.last().map_or("", |id| source.node_text(*id));
    let inner = named_child_of_kind(dot, "exprCall");
    if let Some(inner) = inner.filter(|_| !method.is_empty() && is_js_word(method)) {
        let inner_callee = match inner.named_child(0) {
            Some(first) if first.kind() == "exprDot" => pascal_identifier_names(ctx, first),
            Some(first) if first.kind() == "identifier" => source.node_text(first).to_string(),
            _ => String::new(),
        };
        if is_delphi_type_name(&inner_callee) {
            return format!("{inner_callee}().{method}");
        }
        push_pascal_chain_call(ctx, dot, "args", call);
        return String::new();
    }
    if dot.named_child(0).is_some_and(|receiver| receiver.kind() == "exprDot") {
        push_pascal_chain_call(ctx, dot, "args", call);
        return String::new();
    }
    pascal_identifier_names(ctx, dot)
}

/// The `identifier` children of `dot`, joined with `.`.
fn pascal_identifier_names(ctx: &NativeWalker, dot: Node) -> String {
    let mut cursor = dot.walk();
    let names: Vec<&str> = dot
        .named_children(&mut cursor)
        .filter(|c| c.kind() == "identifier")
        .map(|id| ctx.walk_source().node_text(id))
        .collect();
    names.join(".")
}
