// codechi:test rit
use super::python_attr_call_on;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::ResolvedBy;
use ::shared::{EdgeKind, Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;

    #[test]
    fn zit_attr_call_on_typed_runtime_unknown_absent_and_missing() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class Handler:\n    def execute(self): pass\nclass Owner:\n    h: Handler\n    data = []\n    unclear = unknown\n");
        let mut handler = node("handler", NodeKind::Class, "Handler", "Handler", "a.py", Language::Python, 1);
        handler.end_line = 2;
        let method = node("method", NodeKind::Method, "execute", "Handler::execute", "a.py", Language::Python, 2);
        let mut owner = node("owner", NodeKind::Class, "Owner", "Owner", "a.py", Language::Python, 3);
        owner.end_line = 6;
        for n in [&handler, &method, &owner] { ctx.add_node(n.clone()); }
        let r = uref("caller", "self.h.execute", EdgeKind::Calls.into(), "a.py", Language::Python, 6);
        let hit = python_attr_call_on(&owner, "h", "execute", &r, &ctx, &mut BTreeSet::new()).flatten().unwrap();
        assert_eq!((hit.target_node_id.as_str(), hit.confidence, hit.resolved_by), ("method", 0.85, ResolvedBy::InstanceMethod));
        assert_eq!(python_attr_call_on(&owner, "data", "append", &r, &ctx, &mut BTreeSet::new()), Some(None));
        assert_eq!(python_attr_call_on(&owner, "unclear", "execute", &r, &ctx, &mut BTreeSet::new()), None);
        assert_eq!(python_attr_call_on(&owner, "absent", "execute", &r, &ctx, &mut BTreeSet::new()), None);
        assert_eq!(python_attr_call_on(&owner, "h", "missing", &r, &ctx, &mut BTreeSet::new()), Some(None));
    }
}
