// codechi:test rit
use super::python_subclass_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    fn zit_attr_call_subclass_method_requires_one_descendant() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class Base: pass\nclass Child(Base):\n    def execute(self): pass\nclass Other: \n    def execute(self): pass\nclass Second(Base):\n    def execute(self): pass\n");
        let base = node("base", NodeKind::Class, "Base", "Base", "a.py", Language::Python, 1);
        let child = node("child", NodeKind::Class, "Child", "Child", "a.py", Language::Python, 2);
        let method = node("method", NodeKind::Method, "execute", "Child::execute", "a.py", Language::Python, 3);
        let other = node("other", NodeKind::Class, "Other", "Other", "a.py", Language::Python, 4);
        let other_method = node("other_method", NodeKind::Method, "execute", "Other::execute", "a.py", Language::Python, 5);
        for n in [&base, &child, &method, &other, &other_method] { ctx.add_node(n.clone()); }
        let r = uref("caller", "self.h.execute", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
        let hit = python_subclass_method(&base, "execute", &r, &ctx).unwrap();
        assert_eq!((hit.target_node_id.as_str(), hit.confidence, hit.resolved_by), ("method", 0.8, ResolvedBy::InstanceMethod));
        ctx.add_node(node("second", NodeKind::Class, "Second", "Second", "a.py", Language::Python, 6));
        ctx.add_node(node("second_method", NodeKind::Method, "execute", "Second::execute", "a.py", Language::Python, 7));
        assert!(python_subclass_method(&base, "execute", &r, &ctx).is_none());
        assert!(python_subclass_method(&base, "missing", &r, &ctx).is_none());
    }
}
