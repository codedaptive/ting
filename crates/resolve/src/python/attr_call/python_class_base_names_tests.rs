// codechi:test rit
use super::python_class_base_names;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;
    #[test]
    fn zit_pin_class_names_escape_and_cache_keys() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class CxY(Wrong): class C.Y(Right)\nclass DDD(Wrong): class D+Z(Other)\n");
        let first = node("first", NodeKind::Class, "C.Y", "C.Y", "a.py", Language::Python, 1);
        let second = node("second", NodeKind::Class, "D+Z", "D+Z", "a.py", Language::Python, 2);
        assert_eq!(python_class_base_names(&first, &ctx), vec!["Right"]);
        assert_eq!(python_class_base_names(&second, &ctx), vec!["Other"]);
    }

    #[test]
    fn zit_pin_class_ascii_boundary_and_joined_header() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "notclass C(Wrong); éclass C(\n  pkg.Base,\n  Other\n):\n    pass\n");
        let cls = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
        assert_eq!(python_class_base_names(&cls, &ctx), vec!["pkg.Base", "Other"]);
    }

    // Fork name-matcher.ts:28446-28455.
    #[test]
    fn zit_base_names_drop_generics_metaclass_and_object() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "class C(\n  Base, pkg.Other, Generic[T], object, metaclass=Meta\n):\n    pass\n");
        let cls = node("c", NodeKind::Class, "C", "C", "a.py", Language::Python, 1);
        assert_eq!(python_class_base_names(&cls, &ctx), vec!["Base", "pkg.Other"]);
    }
}
