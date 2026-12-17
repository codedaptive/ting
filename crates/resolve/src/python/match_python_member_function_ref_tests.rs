// codechi:test rit
//! Python member function references.

use super::match_python_member_function_ref;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{Language, Node, NodeKind, ReferenceKind};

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

// Fork name-matcher.ts:296-307, :344-354 returns a unique member as a function-ref.
#[test]
fn zut_self_member_resolves_with_function_ref_confidence() {
    assert_eq!(answer(&fixture(), "self._view", 3), Some(("view".into(), 0.9, ResolvedBy::FunctionRef)));
}

// Fork name-matcher.ts:349-354 permits cls as the receiver.
#[test]
fn zut_cls_classmethod_resolves() {
    assert_eq!(answer(&fixture(), "cls.make", 3), Some(("make".into(), 0.9, ResolvedBy::FunctionRef)));
}

// Fork name-matcher.ts:300-307 rejects the caller and a property.
#[test]
fn zut_caller_and_property_are_not_function_refs() {
    let ctx = fixture();
    assert_eq!(answer(&ctx, "self.execute", 3), None);
    assert_eq!(answer(&ctx, "self.prop", 3), None);
}

// Fork name-matcher.ts:502-507 and :300-304 reject a class returned for an assignment.
#[test]
fn zut_assignment_shadowed_method_is_not_a_function_ref() {
    assert_eq!(answer(&fixture(), "self.shadow", 3), None);
}

// The port handles only the exact receiver self or cls (fork name-matcher.ts:353-355); the fork's other branches,
// self.field through pythonFieldType (:358), other receivers through pythonLocalType (:360) and the name-unique
// fallback (:390), are not ported.
#[test]
fn zut_chained_and_other_receivers_are_not_resolved() {
    let ctx = fixture();
    assert_eq!(answer(&ctx, "self.a._view", 3), None);
    assert_eq!(answer(&ctx, "obj._view", 3), None);
}

// Fork name-matcher.ts:349-354 requires an enclosing class.
#[test]
fn zut_no_enclosing_class_is_not_resolved() {
    assert_eq!(answer(&fixture(), "self._view", 20), None);
}

// Fork name-matcher.ts:349-354 picks the innermost class by start line.
#[test]
fn zut_innermost_class_owns_reference() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class Outer:\n    def run(self): pass\n    class Inner:\n        def execute(self):\n            return self.run\n        def run(self): pass\n");
    for n in [py("outer", NodeKind::Class, "Outer", "Outer", 1, 6), py("outer_run", NodeKind::Method, "run", "Outer::run", 2, 2), py("inner", NodeKind::Class, "Inner", "Outer::Inner", 3, 6), py("caller", NodeKind::Method, "execute", "Outer::Inner::execute", 4, 5), py("inner_run", NodeKind::Method, "run", "Outer::Inner::run", 6, 6)] { ctx.add_node(n); }
    assert_eq!(answer(&ctx, "self.run", 5), Some(("inner_run".into(), 0.9, ResolvedBy::FunctionRef)));
}

// Fork name-matcher.ts:300-304 and :508-510 reject two inherited candidates.
#[test]
fn zut_two_base_members_are_ambiguous() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A:\n    def run(self): pass\nclass B:\n    def run(self): pass\nclass C(A, B):\n    def execute(self):\n        return self.run\n");
    for n in [py("a", NodeKind::Class, "A", "A", 1, 2), py("a_run", NodeKind::Method, "run", "A::run", 2, 2), py("b", NodeKind::Class, "B", "B", 3, 4), py("b_run", NodeKind::Method, "run", "B::run", 4, 4), py("c", NodeKind::Class, "C", "C", 5, 7), py("caller", NodeKind::Method, "execute", "C::execute", 6, 7)] { ctx.add_node(n); }
    assert_eq!(answer(&ctx, "self.run", 7), None);
}

// Fork name-matcher.ts:300-304 filters the member pool to the reference's language family.
#[test]
fn zut_fo6c_pyguard_foreign_language_member_is_not_a_function_ref() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class C:\n    def execute(self):\n        return self.m\n    def m(self): pass\n");
    let mut foreign = py("m", NodeKind::Method, "m", "C::m", 4, 4);
    foreign.language = Language::Javascript;
    for n in [py("class", NodeKind::Class, "C", "C", 1, 4), py("caller", NodeKind::Method, "execute", "C::execute", 2, 3), foreign] { ctx.add_node(n); }
    assert_eq!(answer(&ctx, "self.m", 3), None);
}

// Fork name-matcher.ts:300-304, :502-511: one inherited target through a diamond is unambiguous.
#[test]
fn zut_fo6c_pyguard_diamond_common_member_resolves_once() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "class A:\n    def m(self): pass\nclass B(A):\n    pass\nclass C(A):\n    pass\nclass D(B, C):\n    def execute(self):\n        return self.m\n");
    for n in [py("a", NodeKind::Class, "A", "A", 1, 2), py("m", NodeKind::Method, "m", "A::m", 2, 2), py("b", NodeKind::Class, "B", "B", 3, 4), py("c", NodeKind::Class, "C", "C", 5, 6), py("d", NodeKind::Class, "D", "D", 7, 9), py("caller", NodeKind::Method, "execute", "D::execute", 8, 9)] { ctx.add_node(n); }
    assert_eq!(answer(&ctx, "self.m", 9), Some(("m".into(), 0.9, ResolvedBy::FunctionRef)));
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:296-307, :349-354, :502-520: the moot_memory.py dispatch shape.
    #[test]
    fn zit_dispatch_members_resolve_but_fields_and_properties_do_not() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class MootMemoryHandler:\n    def execute(self):\n        dispatch = {\n            'view': self._view,\n            'add': self._add,\n            'edit': self._edit,\n            'delete': self._delete,\n            'list': self._list,\n            'rename': self._rename,\n        }\n        self.base_url = 'url'\n    def _view(self): pass\n    def _add(self): pass\n    def _edit(self): pass\n    def _delete(self): pass\n    def _list(self): pass\n    def _rename(self): pass\n    @property\n    def property_value(self): pass\n");
        for n in [
            py("handler", NodeKind::Class, "MootMemoryHandler", "MootMemoryHandler", 1, 19),
            py("caller", NodeKind::Method, "execute", "MootMemoryHandler::execute", 2, 11),
            py("view", NodeKind::Method, "_view", "MootMemoryHandler::_view", 12, 12),
            py("add", NodeKind::Method, "_add", "MootMemoryHandler::_add", 13, 13),
            py("edit", NodeKind::Method, "_edit", "MootMemoryHandler::_edit", 14, 14),
            py("delete", NodeKind::Method, "_delete", "MootMemoryHandler::_delete", 15, 15),
            py("list", NodeKind::Method, "_list", "MootMemoryHandler::_list", 16, 16),
            py("rename", NodeKind::Method, "_rename", "MootMemoryHandler::_rename", 17, 17),
            py("prop", NodeKind::Method, "property_value", "MootMemoryHandler::property_value", 19, 19),
        ] { ctx.add_node(n); }
        for (name, line, expected) in [("self._view", 4, "view"), ("self._add", 5, "add"), ("self._edit", 6, "edit"), ("self._delete", 7, "delete"), ("self._list", 8, "list"), ("self._rename", 9, "rename")] {
            assert_eq!(answer(&ctx, name, line), Some((expected.into(), 0.9, ResolvedBy::FunctionRef)), "{name}");
        }
        assert_eq!(answer(&ctx, "self.base_url", 10), None);
        assert_eq!(answer(&ctx, "self.property_value", 10), None);
    }
}
