// codechi:test rit
use super::{python_attr_class, python_class_named, PythonAttrAnswer, PythonDefKind, PythonTypeAnswer};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use std::collections::BTreeSet;

mod integration {
    use super::*;

    // Fork name-matcher.ts:28383-28423.
    #[test]
    fn zit_class_named_imports_aliases_and_namespaces() {
        let user = node("u", NodeKind::Class, "User", "User", "pkg/models.py", Language::Python, 1);
        for (text, spelling) in [
            ("from pkg.models import User", "User"),
            ("from pkg.models import User as U", "U"),
            ("import pkg.models", "pkg.models.User"),
            ("from pkg import models", "models.User"),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_node(user.clone());
            ctx.add_file("use.py", text);
            assert_eq!(python_class_named(spelling, "use.py", &ctx, PythonDefKind::Class), Some(user.clone()), "{text}");
        }
    }

    #[test]
    fn zit_class_named_disagreement_dotted_without_import_and_local_fallback() {
        let mut ctx = MemoryContext::default();
        let local = node("local", NodeKind::Class, "User", "User", "use.py", Language::Python, 1);
        ctx.add_node(local.clone());
        ctx.add_file("use.py", "class User: pass\n");
        assert_eq!(python_class_named("User", "use.py", &ctx, PythonDefKind::Class), Some(local));
        assert_eq!(python_class_named("pkg.User", "use.py", &ctx, PythonDefKind::Class), None);
        ctx.add_node(node("a", NodeKind::Class, "User", "User", "a.py", Language::Python, 1));
        ctx.add_node(node("b", NodeKind::Class, "User", "User", "b.py", Language::Python, 1));
        ctx.add_file("conflict.py", "from a import User\nfrom b import User\n");
        assert_eq!(python_class_named("User", "conflict.py", &ctx, PythonDefKind::Class), None);
    }

    fn reexport_fixture() -> (MemoryContext, ::shared::Node, ::shared::Node) {
        let mut ctx = MemoryContext::default();
        ctx.add_file("use.py", "from pkg import C\nclass Owner:\n    item: C\n");
        ctx.add_file("pkg/__init__.py", "from .c import C\n");
        ctx.add_file("pkg/c.py", "class C: pass\n");
        let c = node("c", NodeKind::Class, "C", "C", "pkg/c.py", Language::Python, 1);
        let mut owner = node("owner", NodeKind::Class, "Owner", "Owner", "use.py", Language::Python, 2);
        owner.end_line = 3;
        ctx.add_node(c.clone());
        ctx.add_node(owner.clone());
        (ctx, owner, c)
    }

    // A fork bug, pinned with the fork's answer: pythonModuleClass only considers pkg.py, pkg/__init__.py and pkg.pyi.
    #[test]
    fn zit_fork_bug_s172_reexported_class_is_unknown() {
        let (ctx, owner, _) = reexport_fixture();
        assert_eq!(python_class_named("C", "use.py", &ctx, PythonDefKind::Class), None);
        assert_eq!(python_attr_class(&owner, "item", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Typed(PythonTypeAnswer::Unknown));
    }

    #[test]
    #[ignore = "fork bug (re-exported class, nm:28365): correct answer"]
    fn zit_correct_s172_reexported_class() {
        let (ctx, owner, c) = reexport_fixture();
        assert_eq!(python_class_named("C", "use.py", &ctx, PythonDefKind::Class), Some(c.clone()));
        assert_eq!(python_attr_class(&owner, "item", &ctx, &mut BTreeSet::new()), PythonAttrAnswer::Typed(PythonTypeAnswer::Class(c)));
    }
}
