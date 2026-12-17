//! Python member function references.

use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{Language, Node, NodeKind, ReferenceKind};
use resolve_python_builtins::match_python_member_function_ref;

fn py(id: &str, kind: NodeKind, name: &str, qualified: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, name, qualified, "a.py", Language::Python, start);
    n.end_line = end;
    n
}

fn reference(name: &str, line: u32) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::FunctionRef, "a.py", Language::Python, line)
}

fn fixture() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class C:\n    def execute(self):\n        return self._view\n    def _view(self):\n        pass\n    @classmethod\n    def make(cls):\n        pass\n    @property\n    def prop(self):\n        pass\n    def init(self):\n        self.shadow = 1\n    def shadow(self):\n        pass\n");
    for n in [
        py("class", NodeKind::Class, "C", "C", 1, 15),
        py("caller", NodeKind::Method, "execute", "C::execute", 2, 3),
        py("view", NodeKind::Method, "_view", "C::_view", 4, 5),
        py("make", NodeKind::Method, "make", "C::make", 7, 8),
        py("prop", NodeKind::Method, "prop", "C::prop", 10, 11),
        py("init", NodeKind::Method, "init", "C::init", 12, 13),
        py("shadow", NodeKind::Method, "shadow", "C::shadow", 14, 15),
    ] { ctx.add_node(n); }
    ctx
}

fn answer(ctx: &MemoryContext, name: &str, line: u32) -> Option<(String, f64, ResolvedBy)> {
    match_python_member_function_ref(&reference(name, line), ctx)
        .map(|r| (r.target_node_id, r.confidence, r.resolved_by))
}

#[test]
fn cls_classmethod_resolves() {
    assert_eq!(answer(&fixture(), "cls.make", 3), Some(("make".into(), 0.9, ResolvedBy::FunctionRef)));
}

#[test]
fn caller_and_property_are_not_function_refs() {
    let ctx = fixture();
    assert_eq!(answer(&ctx, "self.execute", 3), None);
    assert_eq!(answer(&ctx, "self.prop", 3), None);
}

#[test]
fn assignment_shadowed_method_is_not_a_function_ref() {
    assert_eq!(answer(&fixture(), "self.shadow", 3), None);
}

#[test]
fn innermost_class_owns_reference() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Outer:\n    def run(self): pass\n    class Inner:\n        def execute(self):\n            return self.run\n        def run(self): pass\n");
    for n in [py("outer", NodeKind::Class, "Outer", "Outer", 1, 6), py("outer_run", NodeKind::Method, "run", "Outer::run", 2, 2), py("inner", NodeKind::Class, "Inner", "Outer::Inner", 3, 6), py("caller", NodeKind::Method, "execute", "Outer::Inner::execute", 4, 5), py("inner_run", NodeKind::Method, "run", "Outer::Inner::run", 6, 6)] { ctx.add_node(n); }
    assert_eq!(answer(&ctx, "self.run", 5), Some(("inner_run".into(), 0.9, ResolvedBy::FunctionRef)));
}

#[test]
fn two_base_members_are_ambiguous() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A:\n    def run(self): pass\nclass B:\n    def run(self): pass\nclass C(A, B):\n    def execute(self):\n        return self.run\n");
    for n in [py("a", NodeKind::Class, "A", "A", 1, 2), py("a_run", NodeKind::Method, "run", "A::run", 2, 2), py("b", NodeKind::Class, "B", "B", 3, 4), py("b_run", NodeKind::Method, "run", "B::run", 4, 4), py("c", NodeKind::Class, "C", "C", 5, 7), py("caller", NodeKind::Method, "execute", "C::execute", 6, 7)] { ctx.add_node(n); }
    assert_eq!(answer(&ctx, "self.run", 7), None);
}

#[test]
fn fo6c_pyguard_diamond_common_member_resolves_once() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A:\n    def m(self): pass\nclass B(A):\n    pass\nclass C(A):\n    pass\nclass D(B, C):\n    def execute(self):\n        return self.m\n");
    for n in [py("a", NodeKind::Class, "A", "A", 1, 2), py("m", NodeKind::Method, "m", "A::m", 2, 2), py("b", NodeKind::Class, "B", "B", 3, 4), py("c", NodeKind::Class, "C", "C", 5, 6), py("d", NodeKind::Class, "D", "D", 7, 9), py("caller", NodeKind::Method, "execute", "D::execute", 8, 9)] { ctx.add_node(n); }
    assert_eq!(answer(&ctx, "self.m", 9), Some(("m".into(), 0.9, ResolvedBy::FunctionRef)));
}
