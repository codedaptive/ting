// codechi:test rit
use super::python_method_on_class;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;

    #[test]
    fn zit_attr_call_method_on_class_own_inherited_and_missing() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class Base:\n    def execute(self): pass\nclass Child(Base):\n    def own(self): pass\n");
        let base = node("base", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 1);
        let child = node("child", NodeKind::Class, "Child", "Child", "a.py", Language::Python, 3);
        let inherited = node("inherited", NodeKind::Method, "execute", "Base::execute", "a.py", Language::Python, 2);
        let own = node("own", NodeKind::Method, "own", "Child::own", "a.py", Language::Python, 4);
        for n in [&base, &child, &inherited, &own] { ctx.add_node(n.clone()); }
        let r = uref("caller", "self.h.execute", EdgeKind::Calls.into(), "a.py", Language::Python, 4);
        let mut read = BTreeSet::new();
        let hit = python_method_on_class(&child, "execute", &r, &ctx, &mut read).unwrap();
        assert_eq!((hit.target_node_id.as_str(), hit.confidence, hit.resolved_by), ("inherited", 0.8, ResolvedBy::InstanceMethod));
        assert_eq!(read, BTreeSet::from(["a.py".into()]));
        let hit = python_method_on_class(&child, "own", &r, &ctx, &mut BTreeSet::new()).unwrap();
        assert_eq!((hit.target_node_id.as_str(), hit.confidence, hit.resolved_by), ("own", 0.85, ResolvedBy::InstanceMethod));
        assert!(python_method_on_class(&child, "missing", &r, &ctx, &mut BTreeSet::new()).is_none());
    }
}
