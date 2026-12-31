// codechi:test rit
//! Python base list parsing.

use super::python_bases;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:437-500: wrapped bases, type parameters, comments and generic arguments.
#[test]
fn zut_wrapped_parameterized_bases_skip_metaclass() {
    let source = "class Base:\n    pass\nclass Other:\n    pass\nclass Child[T: (int, str)](\n    Base[str], # comment, Bogus\n    Other,\n    metaclass=Meta,\n):\n    pass\n";
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", source);
    for (id, name, start, end) in [("base", "Base", 1, 2), ("other", "Other", 3, 4), ("meta", "Meta", 11, 12)] {
        let mut n = node(id, NodeKind::Class, name, name, "a.py", Language::Python, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    let mut child = node("child", NodeKind::Class, "Child", "Child", "a.py", Language::Python, 5);
    child.end_line = 10;
    ctx.add_node(child.clone());
    assert_eq!(python_bases(&child, &ctx).iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), vec!["base", "other"]);
}

// Fork name-matcher.ts:449-465 stops at the colon, before the body's f(Base).
#[test]
fn zut_fo6c_pyguard_class_body_call_is_not_a_base_list() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Foo:\n    x = f(Base)\nclass Base:\n    pass\n");
    let mut foo = node("foo", NodeKind::Class, "Foo", "Foo", "a.py", Language::Python, 1);
    foo.end_line = 2;
    let mut base = node("base", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 3);
    base.end_line = 4;
    ctx.add_node(foo.clone());
    ctx.add_node(base);
    assert!(python_bases(&foo, &ctx).is_empty());
}

// Fork name-matcher.ts:449-465 does not take a later parenthesized expression as a base list.
#[test]
fn zut_no_base_list_is_empty() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Child:\n    value = Base()\n");
    let mut child = node("child", NodeKind::Class, "Child", "Child", "a.py", Language::Python, 1);
    child.end_line = 2;
    let mut base = node("base", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 4);
    base.end_line = 5;
    ctx.add_node(base);
    assert!(python_bases(&child, &ctx).is_empty());
}
