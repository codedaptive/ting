// codechi:test rit
use super::is_python_import_alias;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind::{Imports, References};
use ::shared::Language::{Python, Ruby};

#[test]
fn zut_python_import_alias_at_reference_column() {
    for (text, name, column, kind, language, line, expected) in [
        ("from dan.testing import scheduler as loop", "loop", 37, Imports, Python, 1, true),
        ("from p import (a as loop, b)", "loop", 20, Imports, Python, 1, true),
        ("from p import loop", "loop", 14, Imports, Python, 1, false),
        ("import scheduler as loop", "scheduler", 7, Imports, Python, 1, false),
        ("from p import x as  loop", "loop", 20, Imports, Python, 1, true),
        ("from p import xas loop", "loop", 18, Imports, Python, 1, false),
        ("from p import x as loop", "other", 19, Imports, Python, 1, false),
        ("from p import x as loop", "loop", 19, References, Python, 1, false),
        ("from p import x as loop", "loop", 19, Imports, Ruby, 1, false),
        ("from p import x as loop", "loop", 19, Imports, Python, 2, false),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.py", text);
        let mut r = uref("f", name, kind.into(), "a.py", language, line);
        r.column = column;
        assert_eq!(is_python_import_alias(&r, &ctx, &ExactNameMemo::default()), expected, "{text}: {r:?}");
    }
}
