// codechi:test rit
use super::python_global_members;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:1421-1446: among overrides choose the nearest declaration all candidate classes inherit.
#[test]
fn zut_global_members_choose_shared_base_declaration() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Base:\n    def m(self): pass\nclass Left(Base):\n    def m(self): pass\nclass Right(Base):\n    def m(self): pass\nx = Left()\nx = Right()\ndef run(): x.m()\n");
    for (id, kind, name, qualified, start, end) in [("base", NodeKind::Class, "Base", "Base", 1, 2), ("base_m", NodeKind::Method, "m", "Base::m", 2, 2), ("left", NodeKind::Class, "Left", "Left", 3, 4), ("left_m", NodeKind::Method, "m", "Left::m", 4, 4), ("right", NodeKind::Class, "Right", "Right", 5, 6), ("right_m", NodeKind::Method, "m", "Right::m", 6, 6)] {
        let mut n = node(id, kind, name, qualified, "a.py", Language::Python, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    let global = node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 7);
    let r = uref("run", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 9);
    let targets = python_global_members(&global, "m", &r, &ctx);
    assert_eq!(targets.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), vec!["base_m"]);
}
