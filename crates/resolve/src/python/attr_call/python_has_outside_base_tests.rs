// codechi:test rit
use super::python_has_outside_base;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;
    // Fork name-matcher.ts:28755-28759.
    #[test]
    fn zit_outside_base_ignores_attribute_less_bases() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "from abc import ABC\nfrom x import View\nclass A(ABC): pass\nclass B(View): pass\n");
        let a = node("a", NodeKind::Class, "A", "A", "a.py", Language::Python, 3);
        let b = node("b", NodeKind::Class, "B", "B", "a.py", Language::Python, 4);
        assert!(!python_has_outside_base(&a, &ctx));
        assert!(python_has_outside_base(&b, &ctx));
    }
}
