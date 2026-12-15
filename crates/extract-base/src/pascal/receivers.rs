use extract_base_context::Walker as _;
use crate::pascal::{
    extract_pascal_call, extract_pascal_parenless_name, is_pascal_header_name, pascal_local_type, named_child_of_kind,
    pascal_scope_at, visit_pascal_block, PASCAL_ROUTINE_TYPE,
};
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::markup::bare_ref;

/// The call read as any call is (`receiver_link`: a link inside another call's receiver chain), then its
/// arguments' routine values captured.
pub(crate) fn extract_pascal_receiver_call(ctx: &mut NativeWalker, call: Node, receiver_link: bool) {
    extract_pascal_call(ctx, call, receiver_link);
    if let Some(args) = named_child_of_kind(call, "exprArgs") {
        ctx.capture_fn_refs(args);
    }
}

/// The calls in the receiver of a call or member access, which the outer reference doesn't cover: `A(1)` in
/// `A(1).B.C`, `GetIndex(x)` in `List[GetIndex(x)].Free`, the call and its arguments' calls in
/// `MD5FileSized(TMeta.ExtendedPath(APath)).IsSame(AKey)`. A paren'd call there is a call like any other (a
/// typecast such as `TButton(Sender)` too, which resolution tells apart). With `names`, a paren-less link (`B` in
/// `A.B.C`, `GetList` in `GetList.Count`) is read for its value, which a function gives: it is a paren-less name.
/// A generic type's receiver (`TList<Integer>.Create`) names a type, not a value.
pub(crate) fn extract_pascal_receiver_calls(ctx: &mut NativeWalker, node: Option<Node>, names: bool) {
    let Some(node) = node else {
        return;
    };
    match node.kind() {
        "identifier" if names => extract_pascal_parenless_name(ctx, node, None),
        "identifier" => {}
        "exprCall" => extract_pascal_receiver_call(ctx, node, true),
        "exprDot" => {
            if names {
                extract_pascal_parenless_name(ctx, node, None);
            }
            extract_pascal_receiver_calls(ctx, node.named_child(0), names);
        }
        "exprTpl" => extract_pascal_receiver_calls(ctx, node.named_child(0), false),
        "exprSubscript" => {
            extract_pascal_receiver_calls(ctx, node.named_child(0), names);
            if let Some(index) = named_child_of_kind(node, "exprArgs") {
                visit_pascal_block(ctx, index, false);
            }
        }
        _ => visit_pascal_block(ctx, node, false),
    }
}

/// The chain's names, head first, the calls' arguments and dereferences left out
/// (`Logger.TLog.Create().Write` is `[Logger, TLog, Create, Write]`, `GetPanel(1).Series` is `[GetPanel, Series]`,
/// `a^.Copy` is `[a, Copy]`, as Delphi dereferences a pointer for a member anyway). `None` when a link is anything
/// else (an index, a cast in parentheses, a generic type).
pub(crate) fn pascal_chain_links(ctx: &NativeWalker, node: Node) -> Option<Vec<String>> {
    let mut links = Vec::new();
    let mut n = node;
    loop {
        match n.kind() {
            "exprDot" => {
                let last = n.named_child(n.named_child_count().checked_sub(1)?);
                let last = last.filter(|l| l.kind() == "identifier")?;
                links.push(ctx.walk_source().node_text(last).to_string());
            }
            "exprCall" => {}
            "exprUnary" if is_dereference(n) => {}
            _ => break,
        }
        n = n.named_child(0)?;
    }
    if n.kind() != "identifier" {
        return None;
    }
    links.push(ctx.walk_source().node_text(n).to_string());
    links.reverse();
    Some(links)
}

/// `a^`: an `exprUnary` whose last named child is the `^`.
fn is_dereference(unary: Node) -> bool {
    unary
        .named_child_count()
        .checked_sub(1)
        .and_then(|last| unary.named_child(last))
        .is_some_and(|last| last.kind() == "kHat")
}

/// `FPanel.Series.BeginUpdate;` (`mode` `call`, a statement) or `FPanel.Series().Clear(1)`,
/// `TLog.Create.Write('x')` (`args`, written with its arguments): a references ref at `at` named
/// `{mode@Class}.Head.Link.Method`, which resolution (the fork's resolution/pascal-scope) links to the method of what each
/// link is declared to be or to nothing, never to a namesake of the last name. A head the routine declares is
/// written as its declared type (`:TPanel`), and one declared with no class or a routine type records nothing. In
/// a `with` body only a chain from `Self` or from a name declared with its type is recorded. Nothing for a chain
/// with a link that is no name (`Items[0].Series.Clear`), nor for a routine header a broken tree parsed as one.
pub(crate) fn push_pascal_chain_call(ctx: &mut NativeWalker, callee: Node, mode: &str, at: Node) {
    if is_pascal_header_name(ctx, callee) {
        return;
    }
    let caller = ctx.node_stack.last().cloned();
    let scope = pascal_scope_at(ctx, at);
    let links = pascal_chain_links(ctx, callee);
    let (Some(caller), Some(scope), Some(mut links)) = (caller, scope, links) else {
        return;
    };
    let head = links[0].to_lowercase();
    let local = pascal_local_type(ctx, &head, scope.text);
    // The fork's `!local`: undeclared, declared with no type, or (as JavaScript reads it) an empty type.
    let untyped = local
        .as_ref()
        .and_then(|declared| declared.as_deref())
        .is_none_or(str::is_empty);
    if ctx.pascal.with_depth > 0 && untyped && head != "self" {
        return;
    }
    if let Some(local) = local {
        match local {
            Some(declared) if declared != PASCAL_ROUTINE_TYPE => links[0] = format!(":{declared}"),
            _ => return,
        }
    }
    let class = scope
        .class_qn
        .as_deref()
        .filter(|qn| !qn.is_empty())
        .map_or(String::new(), |qn| format!("@{qn}"));
    let (line, column) = ctx.position(ctx.layer.start_position(at).row, ctx.layer.start_byte(at));
    let reference_name = format!("{{{mode}{class}}}.{}", links.join("."));
    ctx.result
        .unresolved_references
        .push(bare_ref(&caller, reference_name, EdgeKind::References, line, column));
}
