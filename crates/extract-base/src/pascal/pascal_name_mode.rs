//! How a Pascal name written without parentheses may run a routine where it stands (the fork's pascalNameMode and
//! PascalNameMode, tree-sitter.ts:790-796, 10051-10105).

use extract_base_context::Walker as _;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// The fork's `PascalNameMode` for `name` in `parent` (see the fork's resolution/pascal-scope): `"call"` as a statement of
/// its own, `"read"` for its value in an expression or an argument, `"ref"` as the method an event is given
/// (`OnClick := ButtonClick`, `@Obj.Method`), `"recv"` as what is indexed; `None` where it can't run one (an
/// assignment's target, a case label, a set literal, a type).
pub(crate) fn pascal_name_mode(ctx: &NativeWalker, name: Node, parent: Node) -> Option<&'static str> {
    let is = |field: &str| parent.child_by_field_name(field) == Some(name);
    match parent.kind() {
        "statement" => (parent.named_child_count() == 1 && name.kind() == "identifier").then_some("call"),
        "exprSubscript" => (parent.named_child(0) == Some(name)).then_some("recv"),
        "assignment" => pascal_assigned_mode(ctx, name, parent),
        "exprArgs" => parent
            .parent()
            .is_some_and(|call| matches!(call.kind(), "exprCall" | "exprSubscript" | "inherited"))
            .then_some("read"),
        "exprBinary" => {
            let mut cursor = parent.walk();
            let op = parent
                .named_children(&mut cursor)
                .find(|c| *c != name && is_keyword_kind(c.kind()));
            // `X is TFoo`, `X as TFoo`: the type after the operator is no value.
            let type_test = op.is_some_and(|op| matches!(op.kind(), "kIs" | "kAs"));
            (!type_test || parent.named_child(0) == Some(name)).then_some("read")
        }
        // `@Obj.Method` takes a method's address, a method pointer whatever it is given to; `@Handler` is a
        // function value, which the function-value capture records.
        "exprUnary" if parent.child(0).is_some_and(|c| c.kind() == "kAt") => (name.kind() == "exprDot").then_some("ref"),
        "exprUnary" | "case" | "exprParens" => Some("read"),
        "if" | "ifElse" | "while" | "repeat" => is("condition").then_some("read"),
        "foreach" => is("iterable").then_some("read"),
        "for" => is("end").then_some("read"),
        _ => None,
    }
}

/// A value assigned: `ref` when the target's last name is an event's (`OnGet`, `FOnGet`), else `read`; `None` for
/// the target itself.
fn pascal_assigned_mode(ctx: &NativeWalker, name: Node, assignment: Node) -> Option<&'static str> {
    let target = assignment.named_child(0).filter(|t| *t != name)?;
    let last = if target.kind() == "exprDot" {
        let mut cursor = target.walk();
        let last = target.named_children(&mut cursor).filter(|c| c.kind() == "identifier").last();
        last
    } else {
        Some(target)
    };
    let event = last.is_some_and(|last| is_event_name(ctx.walk_source().node_text(last)));
    Some(if event { "ref" } else { "read" })
}

/// `/^k[A-Z]/` on a node kind: the grammar's keyword and operator nodes (`kIs`, `kAdd`).
fn is_keyword_kind(kind: &str) -> bool {
    let b = kind.as_bytes();
    b.len() >= 2 && b[0] == b'k' && b[1].is_ascii_uppercase()
}

/// `/^F?On[A-Z]/`: an event's name (`OnClick`, `FOnChange`).
fn is_event_name(name: &str) -> bool {
    let rest = name.strip_prefix('F').filter(|r| r.starts_with("On")).unwrap_or(name);
    rest.strip_prefix("On")
        .is_some_and(|r| r.as_bytes().first().is_some_and(u8::is_ascii_uppercase))
}
