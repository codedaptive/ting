// codechi:test rit
//! Python class member lookup and shadowing.

use super::python_members;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

fn py(id: &str, kind: NodeKind, name: &str, qualified: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, name, qualified, "a.py", Language::Python, start);
    n.end_line = end;
    n
}

fn ids(nodes: Vec<Node>) -> Vec<String> {
    nodes.into_iter().map(|n| n.id).collect()
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_member_assignments_are_literal_and_independent() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class C:\n    self.foobar = foo\n    self.aXb = a.b\n    self.other = 1\n");
        let class = py("class", NodeKind::Class, "C", "C", 1, 4);
        ctx.add_node(class.clone());
        ctx.add_node(py("foo", NodeKind::Method, "foo", "C::foo", 1, 1));
        ctx.add_node(py("dot", NodeKind::Method, "a.b", "C::a.b", 1, 1));
        ctx.add_node(py("other", NodeKind::Method, "other", "C::other", 1, 1));
        assert_eq!(ids(python_members(&class, "foo", &ctx)), ["foo"]);
        assert_eq!(ids(python_members(&class, "a.b", &ctx)), ["dot"]);
        assert_eq!(ids(python_members(&class, "other", &ctx)), ["class"]);
    }
}

// Fork name-matcher.ts:502-511: own members take precedence over base members.
#[test]
fn zut_own_member_wins_over_base() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Base:\n    def run(self): pass\nclass Child(Base):\n    def run(self): pass\n");
    let base = py("base", NodeKind::Class, "Base", "Base", 1, 2);
    let child = py("child", NodeKind::Class, "Child", "Child", 3, 4);
    for n in [base, child.clone(), py("base_run", NodeKind::Method, "run", "Base::run", 2, 2), py("child_run", NodeKind::Method, "run", "Child::run", 4, 4)] {
        ctx.add_node(n);
    }
    assert_eq!(ids(python_members(&child, "run", &ctx)), vec!["child_run"]);
}

// Fork name-matcher.ts:505-507: assignments and annotations shadow even an existing method.
#[test]
fn zut_assignment_and_annotation_shadow_method_with_class() {
    for assignment in ["self.x = 1", "x: int", "x = 1"] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", &format!("class C:\n    def init(self):\n        {assignment}\n    def x(self): pass\n"));
        let class = py("class", NodeKind::Class, "C", "C", 1, 4);
        ctx.add_node(class.clone());
        ctx.add_node(py("method", NodeKind::Method, "x", "C::x", 4, 4));
        assert_eq!(ids(python_members(&class, "x", &ctx)), vec!["class"], "{assignment}");
    }
}

// Fork name-matcher.ts:508-510 searches bases only when no own member exists.
#[test]
fn zut_member_is_found_in_base() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Base:\n    def run(self): pass\nclass Child(Base):\n    pass\n");
    let child = py("child", NodeKind::Class, "Child", "Child", 3, 4);
    for n in [py("base", NodeKind::Class, "Base", "Base", 1, 2), child.clone(), py("run", NodeKind::Method, "run", "Base::run", 2, 2)] {
        ctx.add_node(n);
    }
    assert_eq!(ids(python_members(&child, "run", &ctx)), vec!["run"]);
}

// Fork name-matcher.ts:502-511 visits a common ancestor once in a diamond.
#[test]
fn zut_fo6c_pyguard_diamond_inheritance_returns_common_member_once() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A:\n    def m(self): pass\nclass B(A):\n    pass\nclass C(A):\n    pass\nclass D(B, C):\n    pass\n");
    let d = py("d", NodeKind::Class, "D", "D", 7, 8);
    for n in [py("a", NodeKind::Class, "A", "A", 1, 2), py("m", NodeKind::Method, "m", "A::m", 2, 2), py("b", NodeKind::Class, "B", "B", 3, 4), py("c", NodeKind::Class, "C", "C", 5, 6), d.clone()] { ctx.add_node(n); }
    assert_eq!(ids(python_members(&d, "m", &ctx)), vec!["m"]);
}

// Fork name-matcher.ts:510 deduplicates inherited results by id.
#[test]
fn zut_fo6c_pyguard_inherited_duplicate_node_ids_are_deduplicated() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A:\n    def m(self): pass\nclass D(A):\n    pass\n");
    let d = py("d", NodeKind::Class, "D", "D", 3, 4);
    let method = py("m", NodeKind::Method, "m", "A::m", 2, 2);
    for n in [py("a", NodeKind::Class, "A", "A", 1, 2), method.clone(), method, d.clone()] { ctx.add_node(n); }
    assert_eq!(ids(python_members(&d, "m", &ctx)), vec!["m"]);
}

// Fork name-matcher.ts:502-504 permits 16 classes, but not a 17th.
#[test]
fn zut_fo6c_pyguard_sixteen_class_visit_limit_has_an_inclusive_boundary() {
    let mut ctx = MemoryContext::default();
    let mut source = String::new();
    for i in 0u32..=16 {
        let name = format!("C{i}");
        let line = i * 3 + 1;
        if i < 16 {
            source.push_str(&format!("class {name}(C{}):\n", i + 1));
        } else {
            source.push_str(&format!("class {name}:\n"));
        }
        let body = match i { 15 => "    def near(self): pass\n\n", 16 => "    def far(self): pass\n\n", _ => "    pass\n\n" };
        source.push_str(body);
        ctx.add_node(py(&name, NodeKind::Class, &name, &name, line, line + 1));
    }
    ctx.add_file("a.py", &source);
    ctx.add_node(py("near", NodeKind::Method, "near", "C15::near", 47, 47));
    ctx.add_node(py("far", NodeKind::Method, "far", "C16::far", 50, 50));
    let root = py("C0", NodeKind::Class, "C0", "C0", 1, 2);
    assert_eq!(ids(python_members(&root, "near", &ctx)), vec!["near"]);
    assert_eq!(ids(python_members(&root, "far", &ctx)), Vec::<String>::new());
}

// Fork name-matcher.ts:502-504 prevents cycles in inheritance.
#[test]
fn zut_base_cycle_terminates_without_a_member() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A(B):\n    pass\nclass B(A):\n    pass\n");
    let a = py("a", NodeKind::Class, "A", "A", 1, 2);
    ctx.add_node(a.clone());
    ctx.add_node(py("b", NodeKind::Class, "B", "B", 3, 4));
    assert!(python_members(&a, "missing", &ctx).is_empty());
}
