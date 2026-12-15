use extract_base_context::Walker as _;
use crate::pascal::{
    declare_pascal_local, extract_pascal_def_proc, pascal_method_index, named_child_of_kind, pascal_routine_locals,
    pascal_signature, visit_pascal_block,
};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra, PascalScope};

/// A function node for the nested routine, qualified under the routine it is nested in
/// (`TFoo::Bar::Inner`), whose own declarations and body are walked with it as their caller. A header whose name
/// is not a plain identifier makes nothing.
pub(crate) fn extract_pascal_nested_routine(ctx: &mut NativeWalker, node: Node, class_qn: Option<String>, outer: &str) {
    let Some(header) = named_child_of_kind(node, "declProc") else {
        return;
    };
    let Some(name) = header.child_by_field_name("name").filter(|name| name.kind() == "identifier") else {
        return;
    };
    let name = ctx.walk_source().node_text(name);
    let qualified_name = format!("{outer}::{name}");
    let extra = NodeExtra {
        qualified_name: Some(qualified_name.clone()),
        signature: pascal_signature(ctx, header),
        ..NodeExtra::default()
    };
    let Some(index) = ctx.create_node(NodeKind::Function, name, node, extra) else {
        return;
    };
    let id = ctx.result.nodes[index].id.clone();
    walk_pascal_routine(ctx, node, id, class_qn, name.to_lowercase(), &move |_| qualified_name.clone());
}

/// A function node made from the routine's header, with the hooks' signature and visibility, indexed under
/// `full_key` and, unless taken, `short_key`, so a later implementation of the same name finds it. Its ID, or
/// `None` when no node was made.
pub(crate) fn extract_pascal_free_routine(
    ctx: &mut NativeWalker,
    header: Node,
    name: &str,
    full_key: String,
    short_key: String,
) -> Option<String> {
    let extra = NodeExtra {
        signature: pascal_signature(ctx, header),
        visibility: ctx.extractor.metadata().visibility_in(header, &ctx.walk_source()),
        ..NodeExtra::default()
    };
    let index = ctx.create_node(NodeKind::Function, name, header, extra)?;
    let id = ctx.result.nodes[index].id.clone();
    let methods = pascal_method_index(ctx);
    methods.insert(full_key, id.clone());
    methods.entry(short_key).or_insert_with(|| id.clone());
    Some(id)
}

/// The routine's `var` and `const` sections join its locals in order; a routine nested in it (between its header
/// and its first `block`) is a function of its own qualified under `qualified_name`, seeing the names declared
/// above it; the first `block` is the body (`{$IFDEF}`s around two bodies leave a second). Where the routine's
/// tree has errors, its parse can swallow the unit's routines after it, which start their lines at or before
/// its column: those, and any routine after the body, are walked as the unit's once this one is done.
pub(crate) fn walk_pascal_routine(
    ctx: &mut NativeWalker,
    node: Node,
    routine_id: String,
    class_qn: Option<String>,
    routine: String,
    qualified_name: &dyn Fn(&NativeWalker) -> String,
) {
    let locals = pascal_routine_locals(ctx, node, true);
    let (start_line, column) = ctx.position(ctx.layer.start_position(node).row, ctx.layer.start_byte(node));
    ctx.pascal.scopes.push(PascalScope {
        locals,
        class_qn: class_qn.clone(),
        routine: Some(routine),
        start_line,
    });
    ctx.push_scope(routine_id);
    let mut block = None;
    let mut misplaced = Vec::new();
    let broken = node.has_error();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "declVars" | "declConsts" => declare_pascal_section(ctx, child),
            "defProc" => {
                let outdented = broken
                    && ctx
                        .position(ctx.layer.start_position(child).row, ctx.layer.start_byte(child))
                        .1
                        <= column;
                if block.is_some() || outdented {
                    misplaced.push(child);
                } else {
                    let outer = qualified_name(ctx);
                    extract_pascal_nested_routine(ctx, child, class_qn.clone(), &outer);
                }
            }
            "block" if block.is_none() => block = Some(child),
            _ => {}
        }
    }
    if let Some(block) = block {
        visit_pascal_block(ctx, block, false);
    }
    ctx.pop_scope();
    ctx.pascal.scopes.pop();
    for child in misplaced {
        extract_pascal_def_proc(ctx, child);
    }
}

/// Each declaration of a `var` or `const` section declared in the innermost scope.
fn declare_pascal_section(ctx: &mut NativeWalker, section: Node) {
    let Some(mut locals) = ctx.pascal.scopes.last_mut().map(|scope| std::mem::take(&mut scope.locals)) else {
        return;
    };
    let mut cursor = section.walk();
    for decl in section.named_children(&mut cursor) {
        declare_pascal_local(ctx, &mut locals, decl);
    }
    if let Some(scope) = ctx.pascal.scopes.last_mut() {
        scope.locals = locals;
    }
}
