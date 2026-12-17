// codechi:test rit
use super::python_hierarchy_known;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_attr_call_hierarchy_known_caps_walk_before_sixth_class() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class A(B): pass\nclass B(C): pass\nclass C(D): pass\nclass D(E): pass\nclass E(F): pass\nclass F(Missing): pass\n");
        for (name, line) in [("A", 1), ("B", 2), ("C", 3), ("D", 4), ("E", 5), ("F", 6)] {
            ctx.add_node(node(name, NodeKind::Class, name, name, "a.py", Language::Python, line));
        }
        let a = node("A", NodeKind::Class, "A", "A", "a.py", Language::Python, 1);
        let b = node("B", NodeKind::Class, "B", "B", "a.py", Language::Python, 2);
        assert!(python_hierarchy_known(&a, &ctx));
        assert!(!python_hierarchy_known(&b, &ctx));
    }

    #[test]
    fn zit_attr_call_hierarchy_known_project_external_and_unknown_bases() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "import unittest\nclass Base: pass\nclass Known(Base): pass\nclass External(unittest.TestCase): pass\nclass Unknown(Missing): pass\nclass Indirect(Unknown): pass\n");
        let base = node("base", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 2);
        let known = node("known", NodeKind::Class, "Known", "Known", "a.py", Language::Python, 3);
        let external = node("external", NodeKind::Class, "External", "External", "a.py", Language::Python, 4);
        let unknown = node("unknown", NodeKind::Class, "Unknown", "Unknown", "a.py", Language::Python, 5);
        let indirect = node("indirect", NodeKind::Class, "Indirect", "Indirect", "a.py", Language::Python, 6);
        for n in [&base, &known, &external, &unknown, &indirect] { ctx.add_node(n.clone()); }
        assert!(python_hierarchy_known(&base, &ctx));
        assert!(python_hierarchy_known(&known, &ctx));
        assert!(python_hierarchy_known(&external, &ctx));
        assert!(!python_hierarchy_known(&unknown, &ctx));
        assert!(!python_hierarchy_known(&indirect, &ctx));
    }
}
