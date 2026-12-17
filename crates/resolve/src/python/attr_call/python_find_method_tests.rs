// codechi:test rit
use super::python_find_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;
    // Fork name-matcher.ts:28477-28499.
    #[test]
    fn zit_find_method_own_precedes_inherited_and_records_reads() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class Base: pass\nclass Child(Base): pass\n");
        let base = node("b", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 1);
        let child = node("c", NodeKind::Class, "Child", "Child", "a.py", Language::Python, 2);
        let inherited = node("m", NodeKind::Method, "run", "Base::run", "a.py", Language::Python, 1);
        ctx.add_node(base); ctx.add_node(child.clone()); ctx.add_node(inherited.clone());
        let mut read = BTreeSet::new();
        assert_eq!(python_find_method(&child, "run", &ctx, &mut read), Some((inherited, true)));
        assert_eq!(read, BTreeSet::from(["a.py".into()]));
        let own = node("o", NodeKind::Method, "run", "Child::run", "a.py", Language::Python, 2);
        ctx.add_node(own.clone());
        assert_eq!(python_find_method(&child, "run", &ctx, &mut BTreeSet::new()), Some((own, false)));
    }

    #[test]
    fn zit_find_method_stops_after_five_classes() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class A(B): pass\nclass B(C): pass\nclass C(D): pass\nclass D(E): pass\nclass E(F): pass\nclass F: pass\n");
        for (name, line) in [("A", 1), ("B", 2), ("C", 3), ("D", 4), ("E", 5), ("F", 6)] {
            ctx.add_node(node(name, NodeKind::Class, name, name, "a.py", Language::Python, line));
        }
        ctx.add_node(node("m", NodeKind::Method, "run", "F::run", "a.py", Language::Python, 6));
        let a = node("A", NodeKind::Class, "A", "A", "a.py", Language::Python, 1);
        assert_eq!(python_find_method(&a, "run", &ctx, &mut BTreeSet::new()), None);
    }
}
