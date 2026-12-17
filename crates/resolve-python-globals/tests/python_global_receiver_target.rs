use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_python_globals::{GlobalTarget, python_global_receiver_target};

#[test]
fn global_receiver_target_distinguishes_open_and_no_target() {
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

#[test]
fn global_receiver_target_nested_def_shadows_global() {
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
