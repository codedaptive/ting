use extract_base_context::Walker as _;
use crate::pascal::{
    declare_pascal_inline, extract_pascal_call, extract_pascal_const, extract_pascal_decl_type, extract_pascal_def_proc,
    extract_pascal_member, extract_pascal_module, extract_pascal_parenless_call, extract_pascal_parenless_name,
    extract_pascal_receiver_call, extract_pascal_receiver_calls, extract_pascal_uses, extract_pascal_vars, is_pascal_header_name,
    learn_pascal_variable, named_child_of_kind, pascal_routine_locals, visit_pascal_outer_block,
};
use ::tree_sitter::Node;
use crate::context::{NativeWalker, PascalScope};

/// Each named child of `node`, recursively, for its calls, the names it declares and the bare names it reads.
/// With `declarations`, a child that is a declaration (`decl…`, `defProc`, `interface`, `implementation`) is
/// visited as one; a `begin … end` block inside holds statements only. Function values are captured here, since
/// Pascal bodies are not walked by the generic dispatch (`OnFire := Handler`, `RegisterHandler(TargetCb)`).
pub(crate) fn visit_pascal_block(ctx: &mut NativeWalker, node: Node, declarations: bool) {
    stack_guard!();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        let kind = child.kind();
        if declarations && (kind.starts_with("decl") || matches!(kind, "defProc" | "interface" | "implementation")) {
            ctx.visit_node(child);
            continue;
        }
        ctx.capture_fn_refs(child);
        declare_pascal_inline(ctx, child);
        learn_pascal_variable(ctx, child);
        match kind {
            "exprCall" => {
                extract_pascal_call(ctx, child, false);
                if let Some(args) = named_child_of_kind(child, "exprArgs") {
                    ctx.capture_fn_refs(args);
                }
            }
            "exprDot" => visit_pascal_dot(ctx, child, node),
            "identifier" => extract_pascal_parenless_name(ctx, child, Some(node)),
            "with" => {
                ctx.pascal.with_depth += 1;
                visit_pascal_block(ctx, child, declarations);
                ctx.pascal.with_depth -= 1;
            }
            "lambda" => visit_pascal_lambda(ctx, child, declarations),
            _ => visit_pascal_block(ctx, child, declarations && kind != "block"),
        }
    }
}

/// A statement that is a bare `exprDot` is a paren-less call (`Obj.Free;`, `TFoo.GetInstance.DoIt;`) unless it is
/// a routine header a tree with errors parsed as one. Anywhere else a bare `exprDot` may be a field or property
/// read: only the paren'd calls of its receiver chain are calls (`X := A(1).B.C` reads `A(1)`), and the chain is
/// a paren-less name.
fn visit_pascal_dot(ctx: &mut NativeWalker, dot: Node, parent: Node) {
    if parent.kind() == "statement" {
        if !is_pascal_header_name(ctx, dot) {
            extract_pascal_parenless_call(ctx, dot);
        }
        return;
    }
    match dot.named_child(0) {
        Some(receiver) if receiver.kind() == "exprCall" => extract_pascal_receiver_call(ctx, receiver, false),
        receiver => extract_pascal_receiver_calls(ctx, receiver, true),
    }
    extract_pascal_parenless_name(ctx, dot, Some(parent));
}

/// An anonymous method's body, walked in a scope of its own names that keeps the enclosing routine's class and
/// header line.
fn visit_pascal_lambda(ctx: &mut NativeWalker, lambda: Node, declarations: bool) {
    let outer = ctx.pascal.scopes.last();
    let class_qn = outer.and_then(|scope| scope.class_qn.clone());
    let start_line = outer.map_or(0, |scope| scope.start_line);
    let locals = pascal_routine_locals(ctx, lambda, false);
    ctx.pascal.scopes.push(PascalScope {
        locals,
        class_qn,
        routine: None,
        start_line,
    });
    visit_pascal_block(ctx, lambda, declarations);
    ctx.pascal.scopes.pop();
}

/// Handles a Pascal-specific node and says whether it did, so the generic dispatch skips its subtree.
pub fn visit_pascal_node(ctx: &mut NativeWalker, node: Node) -> bool {
    match node.kind() {
        "unit" | "program" | "library" => extract_pascal_module(ctx, node),
        // The name lives on `declType`; the inner node decides the kind.
        "declType" => extract_pascal_decl_type(ctx, node),
        "declUses" => extract_pascal_uses(ctx, node),
        "declConsts" => {
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                if child.kind() == "declConst" {
                    extract_pascal_const(ctx, child);
                }
            }
        }
        "declConst" => extract_pascal_const(ctx, node),
        // Containers: a `declSection`'s members read their visibility through the hooks.
        "declTypes" | "declSection" | "interface" | "implementation" => ctx.visit_named_children(node),
        "declVars" => extract_pascal_vars(ctx, node),
        // The declaration in the interface section has the node; the implementation adds its calls.
        "defProc" => extract_pascal_def_proc(ctx, node),
        "declProp" | "declField" => extract_pascal_member(ctx, node),
        "exprCall" => extract_pascal_call(ctx, node, false),
        "block" | "blockTr" | "initialization" | "finalization" => visit_pascal_outer_block(ctx, node),
        _ => return false,
    }
    true
}
