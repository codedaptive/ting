use extract_base_context::Walker as _;
use crate::pascal::{named_child_of_kind, pascal_type_name, PASCAL_ROUTINE_TYPE};
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use std::collections::HashMap;

/// Each `identifier` child of `decl`, lowercased, into `names` with the type the declaration gives it (its
/// first `type` or `typeref` child, as `pascal_local_type_name` names it).
pub(crate) fn declare_pascal_local(ctx: &NativeWalker, names: &mut HashMap<String, Option<String>>, decl: Node) {
    let mut cursor = decl.walk();
    let declared = decl
        .named_children(&mut cursor)
        .find(|c| matches!(c.kind(), "type" | "typeref"));
    let type_name = pascal_local_type_name(ctx, declared);
    for id in decl.named_children(&mut cursor).filter(|c| c.kind() == "identifier") {
        names.insert(ctx.walk_source().node_text(id).to_lowercase(), type_name.clone());
    }
}

/// An inline `var`, a `for` or `for … in` loop's variable, or an `on E: EFoo do` handler's joins the innermost
/// scope's locals before the code that uses it is walked. `var List := TStringList.Create;` with no written type
/// takes the class it creates. A loop over a name already declared keeps the declared type.
pub(crate) fn declare_pascal_inline(ctx: &mut NativeWalker, node: Node) {
    if ctx.pascal.scopes.is_empty() {
        return;
    }
    let (id, type_name) = match node.kind() {
        "varAssignDef" | "varDef" => {
            let mut cursor = node.walk();
            let declared = node
                .named_children(&mut cursor)
                .find(|c| matches!(c.kind(), "typeref" | "type"));
            let type_name = pascal_local_type_name(ctx, declared).or_else(|| pascal_created_class(ctx, node));
            (named_child_of_kind(node, "identifier"), type_name)
        }
        "foreach" => (node.child_by_field_name("iterator"), None),
        "for" => (named_child_of_kind(node, "assignment").and_then(|a| a.named_child(0)), None),
        "exceptionHandler" => (
            node.child_by_field_name("variable"),
            pascal_type_name(ctx, named_child_of_kind(node, "typeref")),
        ),
        _ => return,
    };
    let Some(id) = id.filter(|id| id.kind() == "identifier") else {
        return;
    };
    let name = ctx.walk_source().node_text(id).to_lowercase();
    if let Some(scope) = ctx.pascal.scopes.last_mut() {
        if type_name.is_some() || !scope.locals.contains_key(&name) {
            scope.locals.insert(name, type_name);
        }
    }
}

/// The class `TFoo` in `var X := TFoo.Create;`: the value assigned to the declaration is an `exprDot` from a bare
/// identifier to `Create` (any case).
fn pascal_created_class(ctx: &NativeWalker, declaration: Node) -> Option<String> {
    let assignment = declaration.parent().filter(|p| p.kind() == "assignment")?;
    let value = assignment.named_child(assignment.named_child_count().checked_sub(1)?)?;
    if value.kind() != "exprDot" {
        return None;
    }
    let class = value.named_child(0).filter(|c| c.kind() == "identifier")?;
    let ctor = value
        .named_child(value.named_child_count() - 1)
        .filter(|c| c.kind() == "identifier")?;
    ctx.walk_source()
        .node_text(ctor)
        .eq_ignore_ascii_case("create")
        .then(|| ctx.walk_source().node_text(class).to_string())
}

/// `Some(type)` for a name (lowercased) the walked scopes declare, innermost first, or else the text header at
/// index `text` of `text_routines` declares (`Some(None)`: declared with no type a name stands for); `None` when
/// none declares it.
pub(crate) fn pascal_local_type(ctx: &NativeWalker, lower: &str, text: Option<usize>) -> Option<Option<String>> {
    if let Some(scope) = ctx.pascal.scopes.iter().rev().find(|scope| scope.locals.contains_key(lower)) {
        return scope.locals.get(lower).cloned();
    }
    let routines = ctx.pascal.text_routines.as_deref()?;
    routines.get(text?)?.locals.get(lower).cloned()
}

/// `PASCAL_ROUTINE_TYPE` for a routine type written out (a `type` whose first named child is a `declProcRef`),
/// else the class or record name `pascal_type_name` reads.
pub(crate) fn pascal_local_type_name(ctx: &NativeWalker, declared: Option<Node>) -> Option<String> {
    let routine_type = declared
        .filter(|t| t.kind() == "type")
        .and_then(|t| t.named_child(0))
        .is_some_and(|first| first.kind() == "declProcRef");
    if routine_type {
        return Some(PASCAL_ROUTINE_TYPE.to_string());
    }
    pascal_type_name(ctx, declared)
}
