// codechi:test rit
use super::python_exact_name_filter;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4661-4669,14606: only a bare Python call gets the filter; it drops a method and another
    /// file's namesake the call's module binds, and keeps an unbound function.
    #[test]
    fn zit_python_exact_name_filter_bare_calls_only() {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", "obj.red()\nred()\n");
        ctx.add_file("b.py", "red = 1\nred()\n");
        let memo = ExactNameMemo::default();
        let at = |file: &str, line| {
            let mut r = uref("f", "red", EdgeKind::Calls.into(), file, Language::Python, line);
            r.column = 0;
            r
        };
        assert!(python_exact_name_filter(&at("a.py", 1), &ctx, &memo).is_none());
        let function = node("red", NodeKind::Function, "red", "red", "c.py", Language::Python, 1);
        let method = node("m", NodeKind::Method, "red", "C::red", "c.py", Language::Python, 1);
        let unbound = at("a.py", 2);
        let admits = python_exact_name_filter(&unbound, &ctx, &memo).expect("a bare call");
        assert_eq!((admits(&function), admits(&method)), (true, false));
        let bound = at("b.py", 2);
        assert!(!python_exact_name_filter(&bound, &ctx, &memo).expect("a bare call")(&function));
    }

    /// Fork name-matcher.ts:4669,4701-4708,4776-4788: a call whose module binds the name still means a fixture in reach;
    /// the decorator line on the candidate's source (read through `memo`) makes it one, and without it the candidate is
    /// dropped.
    #[test]
    fn zit_python_exact_name_filter_memo_lines_feed_decorator_walk() {
        for (source, expected) in [
            ("import pytest\n@pytest.fixture\ndef red():\n    pass\n", true),
            ("import pytest\n\ndef red():\n    pass\n", false),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("tests/test_x.py", "red = 1\nred()\n");
            ctx.add_file("tests/conftest.py", "from tests.fixtures.cli import *\n");
            ctx.add_file("tests/fixtures/cli.py", source);
            let memo = ExactNameMemo::default();
            let mut r = uref("f", "red", EdgeKind::Calls.into(), "tests/test_x.py", Language::Python, 2);
            r.column = 0;
            let candidate = node("red", NodeKind::Function, "red", "red", "tests/fixtures/cli.py", Language::Python, 3);
            let admits = python_exact_name_filter(&r, &ctx, &memo).expect("a bare call");
            assert_eq!(admits(&candidate), expected, "{source:?}");
        }
    }
}
