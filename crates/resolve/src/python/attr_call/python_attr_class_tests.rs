// codechi:test rit
use super::{python_attr_class, PythonAttrAnswer, PythonTypeAnswer};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;
    // Fork name-matcher.ts:28692-28749.
    #[test]
    fn zit_attr_class_own_typed_untyped_and_absent() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class C: pass\nclass Owner:\n    x: C\n    y = unknown\n");
        let c = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
        let mut owner = node("owner", NodeKind::Class, "Owner", "Owner", "a.py", Language::Python, 2); owner.end_line = 4;
        ctx.add_node(c.clone()); ctx.add_node(owner.clone());
        assert_eq!(python_attr_class(&owner, "x", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Typed(PythonTypeAnswer::Class(c)));
        assert_eq!(python_attr_class(&owner, "y", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Typed(PythonTypeAnswer::Unknown));
        assert_eq!(python_attr_class(&owner, "z", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Absent);
    }

    #[test]
    fn zit_attr_class_bases_agree_or_disagree_and_own_shadows() {
        let c = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
        for (right, expected) in [("C", PythonTypeAnswer::Class(c.clone())), ("D", PythonTypeAnswer::Unknown)] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.py", &format!("class C: pass\nclass D: pass\nclass A:\n    item: C\nclass B:\n    item: {right}\nclass Owner(A, B):\n    pass\nclass Shadow(A):\n    item = unknown\n"));
            let c = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
            let d = node("d", NodeKind::Class, "D", "D", "a.py", Language::Python, 2);
            let mut a = node("a", NodeKind::Class, "A", "A", "a.py", Language::Python, 3); a.end_line = 4;
            let mut b = node("b", NodeKind::Class, "B", "B", "a.py", Language::Python, 5); b.end_line = 6;
            let mut owner = node("owner", NodeKind::Class, "Owner", "Owner", "a.py", Language::Python, 7); owner.end_line = 8;
            let mut shadow = node("shadow", NodeKind::Class, "Shadow", "Shadow", "a.py", Language::Python, 9); shadow.end_line = 10;
            for n in [&c, &d, &a, &b, &owner, &shadow] { ctx.add_node(n.clone()); }
            assert_eq!(python_attr_class(&owner, "item", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Typed(expected));
            assert_eq!(python_attr_class(&shadow, "item", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Typed(PythonTypeAnswer::Unknown));
        }
    }

    #[test]
    fn zit_attr_class_external_base_supplies_runtime_when_no_project_assignment() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "from external import View\nclass Owner(View):\n    pass\n");
        let mut owner = node("owner", NodeKind::Class, "Owner", "Owner", "a.py", Language::Python, 2); owner.end_line = 3;
        ctx.add_node(owner.clone());
        assert_eq!(python_attr_class(&owner, "item", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Typed(PythonTypeAnswer::Runtime));
    }

    #[test]
    fn zit_attr_class_walk_stops_at_five() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class A(B): pass\nclass B(C): pass\nclass C(D): pass\nclass D(E): pass\nclass E(F): pass\nclass F:\n    item: int\n");
        for (name, line) in [("A", 1), ("B", 2), ("C", 3), ("D", 4), ("E", 5), ("F", 6)] {
            let mut cls = node(name, NodeKind::Class, name, name, "a.py", Language::Python, line);
            cls.end_line = if name == "F" { 7 } else { line };
            ctx.add_node(cls);
        }
        let mut a = node("A", NodeKind::Class, "A", "A", "a.py", Language::Python, 1); a.end_line = 1;
        assert_eq!(python_attr_class(&a, "item", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Absent);
    }
}
