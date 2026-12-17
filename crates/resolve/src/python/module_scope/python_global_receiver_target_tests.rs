// codechi:test rit
use super::{python_global_receiver_target, GlobalTarget};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:1387-1413: a known module-global class yields its method node.
#[test]
fn zut_global_receiver_target_returns_method() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class C:\n    def m(self): pass\nx = C()\ndef f():\n    x.m()\n");
    let mut c = node("C", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
    c.end_line = 2;
    ctx.add_node(c);
    let mut method = node("C::m", NodeKind::Method, "m", "C::m", "a.py", Language::Python, 2);
    method.end_line = 2;
    ctx.add_node(method);
    ctx.add_node(node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 3));
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 4);
    f.end_line = 5;
    ctx.add_node(f);
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 5);
    assert!(matches!(python_global_receiver_target("x", "m", &r, &ctx, true), GlobalTarget::Node(n) if n.id == "C::m"));
}

// Fork name-matcher.ts:1387-1413: distinguish not-a-global from a global with an unknown target.
#[test]
fn zut_global_receiver_target_distinguishes_open_and_no_target() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = make()\ndef f():\n    x.m()\n");
    ctx.add_node(node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 1));
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
    f.end_line = 3;
    ctx.add_node(f);
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    assert!(matches!(python_global_receiver_target("y", "m", &r, &ctx, true), GlobalTarget::NotGlobal));
    assert!(matches!(python_global_receiver_target("x", "m", &r, &ctx, true), GlobalTarget::NoTarget));
}

// Fork name-matcher.ts:1393-1401: a `def x` written directly in the calling function binds `x` there.
#[test]
fn zut_global_receiver_target_nested_def_shadows_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class C:\n    def m(self): pass\nx = C()\ndef f():\n    def x(): pass\n    x.m()\n");
    for (id, kind, name, start, end) in [
        ("C", NodeKind::Class, "C", 1, 2),
        ("C::m", NodeKind::Method, "m", 2, 2),
        ("x", NodeKind::Variable, "x", 3, 3),
        ("f", NodeKind::Function, "f", 4, 6),
        ("f::x", NodeKind::Function, "x", 5, 5),
    ] {
        let mut n = node(id, kind, name, id, "a.py", Language::Python, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 6);
    assert!(matches!(python_global_receiver_target("x", "m", &r, &ctx, true), GlobalTarget::NotGlobal));
}
