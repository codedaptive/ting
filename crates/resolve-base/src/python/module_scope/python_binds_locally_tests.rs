// codechi:test zit
use super::python_binds_locally;
use crate::context::MemoryContext;
use crate::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn zut_regex_once_parameter_names_are_literal_and_independent() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "def f(fruitX, aXb,\n      other):\n    pass\n");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    f.end_line = 3;
    ctx.add_node(f);
    let r = uref("f", "call", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    assert!(!python_binds_locally("fruit", &r, &ctx, true));
    assert!(!python_binds_locally("a.b", &r, &ctx, true));
    assert!(python_binds_locally("other", &r, &ctx, true));
    assert!(python_binds_locally("fruitX", &r, &ctx, true));
}

// Fork name-matcher.ts:695-712: a parameter binds locally; a global declaration overrides local assignment.
#[test]
fn zut_local_binding_parameter_and_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "def f(x):\n    global y\n    y = C()\n    x.m()\n");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    f.end_line = 4;
    ctx.add_node(f);
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 4);
    assert!(python_binds_locally("x", &r, &ctx, true));
    assert!(!python_binds_locally("y", &r, &ctx, true));
}

// Fork name-matcher.ts:690-694, :710: with `imports_bind` false a local import of the name is no shadow.
#[test]
fn zut_local_import_binds_only_when_imports_bind() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "def f():\n    import x\n    x.m()\n");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    f.end_line = 3;
    ctx.add_node(f);
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    assert!(python_binds_locally("x", &r, &ctx, true));
    assert!(!python_binds_locally("x", &r, &ctx, false));
}

// Fork name-matcher.ts:695-712: a name the function only reads (a default value, a right-hand side) is the global.
#[test]
fn zut_unbound_name_is_not_local() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "def f(a, b=x):\n    y = x\n    x.m()\n");
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 1);
    f.end_line = 3;
    ctx.add_node(f);
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    assert!(!python_binds_locally("x", &r, &ctx, true));
}
