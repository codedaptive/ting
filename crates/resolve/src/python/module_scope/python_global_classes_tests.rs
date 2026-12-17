// codechi:test rit
use super::python_global_classes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:1121-1137: a global constructor resolves a same-file class.
#[test]
fn zut_global_classes_resolve_written_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class C: pass\nx = C()\ndef f(): x.m()\n");
    let mut c = node("C", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
    c.end_line = 1;
    ctx.add_node(c);
    let global = node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 2);
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    let classes = python_global_classes(&global, &r, &ctx).unwrap();
    assert_eq!(classes.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), vec!["C"]);
}

// Fork name-matcher.ts:1131-1133: an unknown class makes the whole set unknown.
#[test]
fn zut_global_classes_unknown_constructor() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = Missing()\n");
    let global = node("x", NodeKind::Variable, "x", "x", "a.py", Language::Python, 1);
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(python_global_classes(&global, &r, &ctx).is_none());
}
