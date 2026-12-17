// codechi:test zit
use super::python_own_lines;
use crate::context::MemoryContext;
use crate::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:592-604: nested scopes do not belong to the enclosing scope.
#[test]
fn zut_own_lines_exclude_nested_function() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = 1\ndef f():\n    x = 2\ny = 3");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
    f.end_line = 3;
    ctx.add_node(f);
    assert_eq!(python_own_lines(None, "a.py", &ctx), vec![0, 3]);
}

// Fork name-matcher.ts:597-600: a scope owns its lines but a nested def's; a node reaching past its end is no nest.
#[test]
fn zut_own_lines_of_a_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "def f():\n    a = 1\n    def g():\n        b = 2\n    c = 3\ndef h():\n    pass");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    f.end_line = 5;
    let mut g = node("g", NodeKind::Function, "g", "f::g", "a.py", Language::Python, 3);
    g.end_line = 4;
    let mut h = node("h", NodeKind::Function, "h", "h", "a.py", Language::Python, 6);
    h.end_line = 7;
    for n in [f.clone(), g, h] {
        ctx.add_node(n);
    }
    assert_eq!(python_own_lines(Some(&f), "a.py", &ctx), vec![0, 1, 4]);
}

// Fork name-matcher.ts:599: a node starting on the scope's own first line does not nest in it.
#[test]
fn zut_own_lines_node_on_scope_first_line_is_not_nested() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "def f(): return lambda: 1\n    a = 1\n    b = 2");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    f.end_line = 3;
    let mut inner = node("inner", NodeKind::Function, "inner", "f::inner", "a.py", Language::Python, 1);
    inner.end_line = 2;
    ctx.add_node(f.clone());
    ctx.add_node(inner);
    assert_eq!(python_own_lines(Some(&f), "a.py", &ctx), vec![0, 1, 2]);
}
