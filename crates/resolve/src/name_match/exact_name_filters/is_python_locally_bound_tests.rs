// codechi:test rit
use super::is_python_locally_bound;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};
use ::shared::Node;
use std::cell::RefCell;

/// A context with `f` (lines 1-10), `inner` (2-4), `mid` (2-9) and the class `C` (1-3) in `a.py`.
fn nested() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (id, kind, start, end) in
        [("f", NodeKind::Function, 1, 10), ("inner", NodeKind::Method, 2, 4), ("mid", NodeKind::Function, 2, 9), ("C", NodeKind::Class, 1, 3)]
    {
        let mut n = node(id, kind, id, id, "a.py", Language::Python, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    ctx
}

fn call(line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, line)
}

/// Fork name-matcher.ts:4826-4828: the binding is looked up in the innermost function or method holding the call (a
/// class does not count), and at top level in none.
#[test]
fn zut_python_locally_bound_asks_innermost_function() {
    let ctx = nested();
    for (line, expected) in [(3, Some("inner")), (5, Some("mid")), (10, Some("f")), (11, None)] {
        let asked = RefCell::new(None);
        is_python_locally_bound(&call(line), &ctx, &ExactNameMemo::default(), |func: Option<&Node>| {
            *asked.borrow_mut() = Some(func.map(|f| f.id.clone()));
            None
        });
        assert_eq!(asked.into_inner(), Some(expected.map(String::from)), "line {line}");
    }
}

/// Fork name-matcher.ts:4834: bound when the binding's 0-based line is before the call's; everywhere is -1, nowhere
/// never.
#[test]
fn zut_python_locally_bound_compares_binding_line() {
    let ctx = MemoryContext::default();
    for (below, line, expected) in [(Some(2), 3, false), (Some(2), 4, true), (Some(-1), 1, true), (None, 99, false)] {
        assert_eq!(is_python_locally_bound(&call(line), &ctx, &ExactNameMemo::default(), |_| below), expected, "{below:?} {line}");
    }
}

/// Fork name-matcher.ts:4829-4833: the binding line is kept per file, function and name, so a second call in the same
/// function is answered from the memo.
#[test]
fn zut_python_locally_bound_keeps_binding_line() {
    let ctx = MemoryContext::default();
    let memo = ExactNameMemo::default();
    assert!(!is_python_locally_bound(&call(3), &ctx, &memo, |_| Some(2)));
    assert!(is_python_locally_bound(&call(4), &ctx, &memo, |_| unreachable!("kept from the first call")));
}

mod integration {
    use super::*;
    use super::super::python_file_bound_below;

    fn bound(r: &::resolve_base::types::UnresolvedRef, ctx: &MemoryContext, memo: &ExactNameMemo) -> bool {
        is_python_locally_bound(r, ctx, memo, |func| python_file_bound_below(r, func, ctx, memo))
    }

    /// Fork name-matcher.ts:4826-4834,4868-4872: the same assignment binds calls below it, not above it.
    #[test]
    fn zit_python_local_binding_above_and_below_call() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "def f():\n    red()\n    red = value\n    red()\n");
        let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
        f.end_line = 4;
        ctx.add_node(f);
        let memo = ExactNameMemo::default();
        let r = |line| uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, line);
        assert!(!bound(&r(2), &ctx, &memo));
        assert!(bound(&r(4), &ctx, &memo));
    }

    /// Fork name-matcher.ts:4844-4848: docstrings and comments cannot create bindings.
    #[test]
    fn zit_python_local_binding_ignores_docstring_and_comment() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "\"\"\"\nred = 1\n\"\"\"\n# red = 2\nred()\n");
        let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 5);
        assert!(!bound(&r, &ctx, &ExactNameMemo::default()));
    }

    /// Fork name-matcher.ts:4826-4828: the smallest containing function supplies the parameter scope.
    #[test]
    fn zit_python_local_binding_uses_innermost_function() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "def outer(red):\n    def inner():\n        red()\n    red()\n");
        let mut outer = node("outer", NodeKind::Function, "outer", "outer", "a.py", Language::Python, 1);
        outer.end_line = 4;
        let mut inner = node("inner", NodeKind::Function, "inner", "inner", "a.py", Language::Python, 2);
        inner.end_line = 3;
        ctx.add_node(outer);
        ctx.add_node(inner);
        let memo = ExactNameMemo::default();
        let r = |line| uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, line);
        assert!(!bound(&r(3), &ctx, &memo));
        assert!(bound(&r(4), &ctx, &memo));
    }
}
