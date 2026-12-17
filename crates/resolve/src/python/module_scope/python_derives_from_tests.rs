// codechi:test rit
use super::python_derives_from;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:496-500: transitive ancestry counts; unrelated classes do not.
#[test]
fn zut_derives_from_transitive_and_unrelated() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Base: pass\nclass Mid(Base): pass\nclass Leaf(Mid): pass\nclass Other: pass\n");
    let mut base = node("base", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 1);
    let mut mid = node("mid", NodeKind::Class, "Mid", "Mid", "a.py", Language::Python, 2);
    let mut leaf = node("leaf", NodeKind::Class, "Leaf", "Leaf", "a.py", Language::Python, 3);
    let mut other = node("other", NodeKind::Class, "Other", "Other", "a.py", Language::Python, 4);
    for n in [&mut base, &mut mid, &mut leaf, &mut other] {
        n.end_line = n.start_line;
        ctx.add_node(n.clone());
    }
    let r = uref("f", "x.m", EdgeKind::Calls.into(), "a.py", Language::Python, 4);
    assert!(python_derives_from(&leaf, &base, &r, &ctx));
    assert!(!python_derives_from(&other, &base, &r, &ctx));
}
