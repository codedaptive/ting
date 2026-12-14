//! A Pascal name written without parentheses where a parameterless routine may run (the fork's
//! extractPascalParenlessName, tree-sitter.ts:9789-9874).

use extract_base_context::Walker as _;
use crate::pascal::{
    is_pascal_data_name, is_pascal_header_name, is_pascal_not_routine, pascal_assignment_target, pascal_data_names,
    pascal_identifier_path, pascal_local_type, pascal_name_mode, pascal_scope_at, PascalAssignedTo, PascalNameScope,
    PASCAL_ROUTINE_TYPE,
};
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, PascalRead};
use crate::markup::bare_ref;

/// `Before;`, `Result := FProvider.Value + 1`, `if Ready then`, `OnGet := Handler`, `GetList.Count`: a references
/// ref named `{mode}.Name` or `{mode}.Receiver.Name`, a value assigned carrying its target (`{read=Target}`) and
/// the routine's class after an `@` (the fork's resolution/pascal-scope links only a routine the name reaches). A `None`
/// `parent` marks a receiver's link (`recv`). Left out: names the routine declares, `Self`, `Result` and the
/// literals, the class's or unit's data, data-like names read for their value, and in a `with` body all but an
/// event's bare method. A bare name not run as a statement waits in `reads` for the end-of-file flush.
pub(crate) fn extract_pascal_parenless_name(ctx: &mut NativeWalker, name: Node, parent: Option<Node>) {
    let Some(scope) = pascal_scope_at(ctx, name) else {
        return;
    };
    // Where the tree has errors, a routine's header may parse as statements: the name it declares is no call.
    if is_pascal_header_name(ctx, name) {
        return;
    }
    let Some(caller) = ctx.node_stack.last().cloned() else {
        return;
    };
    // Most bare names are the routine's own or the class's data: settled before what the name's place says.
    let source = ctx.walk_source();
    if name.kind() == "identifier" && pascal_own_name(ctx, &source.node_text(name).to_lowercase(), &scope) {
        return;
    }
    let Some(mode) = pascal_parenless_mode(ctx, name, parent) else {
        return;
    };
    let (mode, target) = pascal_assigned_value(ctx, parent, mode, &scope);
    let Some(path) = pascal_name_path(ctx, name, mode, &scope) else {
        return;
    };
    let class = scope.class_qn.as_deref().filter(|qn| !qn.is_empty());
    let class = class.map_or(String::new(), |qn| format!("@{qn}"));
    let (line, column) = ctx.position(ctx.layer.start_position(name).row, ctx.layer.start_byte(name));
    let reference_name = format!("{{{mode}{target}{class}}}.{}", path.join("."));
    let reference = bare_ref(&caller, reference_name, EdgeKind::References, line, column);
    if path.len() == 1 && mode != "call" {
        let name = path[0].to_lowercase();
        ctx.pascal.reads.push(PascalRead {
            reference,
            scope: scope.class_qn.unwrap_or_default(),
            name,
        });
    } else {
        ctx.result.unresolved_references.push(reference);
    }
}

/// A bare name the routine's own declarations, `PASCAL_NOT_ROUTINES` or the class's or unit's data take.
fn pascal_own_name(ctx: &mut NativeWalker, lower: &str, scope: &PascalNameScope) -> bool {
    is_pascal_not_routine(lower)
        || pascal_local_type(ctx, lower, scope.text).is_some()
        || pascal_data_names(ctx, scope.class_qn.as_deref()).contains(lower)
}

/// The name's mode in `parent` (`recv` for a receiver's link). In a `with` body a name may be the object's member,
/// which the object's type would have to say: only the method an event is given is linked there.
fn pascal_parenless_mode(ctx: &NativeWalker, name: Node, parent: Option<Node>) -> Option<&'static str> {
    let mode = parent.map_or(Some("recv"), |parent| pascal_name_mode(ctx, name, parent))?;
    let with_member = ctx.pascal.with_depth > 0 && (mode != "ref" || name.kind() != "identifier");
    (!with_member).then_some(mode)
}

/// A value given to an assignment's target carries the target (`=Target`), whose declared type says whether a
/// method given to it is a method pointer; the mode the target's declaration gives stands where it has no name.
fn pascal_assigned_value(
    ctx: &NativeWalker,
    parent: Option<Node>,
    mode: &'static str,
    scope: &PascalNameScope,
) -> (&'static str, String) {
    let Some(assignment) = parent.filter(|p| p.kind() == "assignment" && ctx.pascal.with_depth == 0) else {
        return (mode, String::new());
    };
    match pascal_assignment_target(ctx, assignment.named_child(0), scope.text) {
        Some(PascalAssignedTo::Mode(assigned)) => (assigned, String::new()),
        Some(PascalAssignedTo::Target(assigned)) => (mode, format!("={assigned}")),
        None => (mode, String::new()),
    }
}

/// The name's path as the reference writes it; `None` when the name is left out. Read for its value, a name
/// Delphi's conventions give to data is never a routine's (see `is_pascal_data_name`). A statement on its own
/// runs a routine, and an event is given one, whatever its name (`btnOKClick`).
fn pascal_name_path(ctx: &mut NativeWalker, name: Node, mode: &str, scope: &PascalNameScope) -> Option<Vec<String>> {
    let path = match name.kind() {
        "identifier" => vec![ctx.walk_source().node_text(name).to_string()],
        _ => pascal_identifier_path(ctx, name)?,
    };
    let read = mode != "call" && mode != "ref";
    if read && path.last().is_some_and(|last| is_pascal_data_name(last)) {
        return None;
    }
    if path.len() > 1 {
        return pascal_dotted_path(ctx, path, mode, scope);
    }
    // A lowercase word read for its value is a local, a field or an enum value (`clRed`), where a C library's
    // functions aren't (`mach_absolute_time`).
    let kept = !pascal_own_name(ctx, &path[0].to_lowercase(), scope) && !(read && is_lower_word(&path[0]));
    kept.then_some(path)
}

/// A dotted name's head the routine declares is written as its declared class (`:TProvider`); one declared with
/// none, a routine type or a pointer type (`PNode`, which no class node declares) is left out, as is a local's
/// member as a receiver (what it reaches is almost always data). `Self` heads a dotted name; the other
/// `PASCAL_NOT_ROUTINES` don't.
fn pascal_dotted_path(ctx: &NativeWalker, mut path: Vec<String>, mode: &str, scope: &PascalNameScope) -> Option<Vec<String>> {
    let lower = path[0].to_lowercase();
    match pascal_local_type(ctx, &lower, scope.text) {
        Some(Some(declared)) if declared != PASCAL_ROUTINE_TYPE && mode != "recv" && !is_pointer_type(&declared) => {
            path[0] = format!(":{declared}");
        }
        Some(_) => return None,
        None if lower != "self" && is_pascal_not_routine(&lower) => return None,
        None => {}
    }
    Some(path)
}

/// `/^[a-z][A-Za-z]*$/`: a lowercase word.
fn is_lower_word(name: &str) -> bool {
    let b = name.as_bytes();
    b.first().is_some_and(u8::is_ascii_lowercase) && b.iter().all(u8::is_ascii_alphabetic)
}

/// `/^P[A-Z]/`: a Delphi pointer type's name (`PNode`).
fn is_pointer_type(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() >= 2 && b[0] == b'P' && b[1].is_ascii_uppercase()
}
