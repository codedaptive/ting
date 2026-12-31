// codechi:test rit
use super::is_bare_python_call;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

/// Whether a Python call to `name` on line 1 of `text`, at `column`, is bare.
fn bare(text: &str, name: &str, column: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", text);
    let mut r = uref("f", name, EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    r.column = column;
    is_bare_python_call(&r, &ctx, &ExactNameMemo::default())
}

/// Fork name-matcher.ts:4647,4650-4651: the name at the column, then `(` after optional whitespace; nothing else.
#[test]
fn zut_python_bare_shape_needs_name_then_paren() {
    for (text, name, column, expected) in [
        ("red(1)", "red", 0, true),
        ("x = red\t(1)", "red", 4, true),
        ("red = 1", "red", 0, false),
        ("red", "red", 0, false),
        ("x.red()", "red", 0, false),
        ("_red_2()", "_red_2", 0, true),
        ("red-x()", "red-x", 0, false),
    ] {
        assert_eq!(bare(text, name, column), expected, "{text}");
    }
}

/// Fork name-matcher.ts:4648-4649: a line the file lacks is no bare call.
#[test]
fn zut_python_bare_shape_missing_line() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "red()");
    let r = uref("f", "red", EdgeKind::Calls.into(), "a.py", Language::Python, 2);
    assert!(!is_bare_python_call(&r, &ctx, &ExactNameMemo::default()));
}

mod integration {
    use super::*;

    /// Fork name-matcher.ts:4644-4652: only a Python calls ref whose column begins a bare name and parenthesis qualifies.
    #[test]
    fn zit_python_bare_shape_and_exclusions() {
        for (text, name, language, kind, column, expected) in [
            ("😀 red (1)", "red", Language::Python, EdgeKind::Calls, 3, true),
            ("obj.red()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("self.red()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("cls.red()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("red()", "red", Language::Python, EdgeKind::References, 0, false),
            ("red()", "red", Language::Ruby, EdgeKind::Calls, 0, false),
            ("redder()", "red", Language::Python, EdgeKind::Calls, 0, false),
            ("1red()", "1red", Language::Python, EdgeKind::Calls, 0, false),
        ] {
            let mut ctx = MemoryContext::default();
            ctx.add_file("a.py", text);
            let mut r = uref("f", name, kind.into(), "a.py", language, 1);
            r.column = column;
            assert_eq!(is_bare_python_call(&r, &ctx, &ExactNameMemo::default()), expected, "{text}");
        }
    }
}
