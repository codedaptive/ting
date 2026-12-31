// codechi:test rit
use super::python_file_bound_below;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

mod integration {
    use super::*;

    fn below(text: &str) -> Option<i64> {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", text);
        let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 9);
        python_file_bound_below(&r, None, &ctx, &ExactNameMemo::default())
    }

    /// Fork name-matcher.ts:4844-4848: the module's bindings are read from code, never from a docstring or comment,
    /// and a `from` import of the name binds nothing.
    #[test]
    fn zit_python_file_bound_below_reads_code_only() {
        assert_eq!(below("red = 1\n"), Some(-1));
        assert_eq!(below("\"\"\"\nred = 1\n\"\"\"\n# red = 2\n"), None);
        assert_eq!(below("from pkg import red\nred = 1\n"), None);
    }
}
