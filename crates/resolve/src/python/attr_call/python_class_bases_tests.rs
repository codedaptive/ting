// codechi:test rit
use super::python_class_bases;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;
    // Fork name-matcher.ts:28430-28443.
    #[test]
    fn zit_class_bases_keep_unresolved_slots() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class Base: pass\nclass C(Base, External): pass\n");
        let base = node("b", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 1);
        let cls = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 2);
        ctx.add_node(base.clone());
        assert_eq!(python_class_bases(&cls, &ctx), vec![Some(base), None]);
    }
}
