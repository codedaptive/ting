// codechi:test rit
use crate::name_match::ExactNameMemo;
use super::is_bare_r_call::is_bare_r_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

/// Whether a `kind` reference to `name` from `language`, on the only line `line`, is a bare R call.
fn bare_as(language: Language, kind: EdgeKind, line: &str, name: &str) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("plot.R", line);
    let r = uref("caller", name, kind.into(), "plot.R", language, 1);
    is_bare_r_call(&r, &ctx, &ExactNameMemo::default())
}

fn bare(line: &str, name: &str) -> bool {
    bare_as(Language::R, EdgeKind::Calls, line, name)
}

/// Fork name-matcher.ts:4496-4499,4505-4506: a plain call, spaces before `(` allowed, wherever on the line.
#[test]
fn plain_function_calls_are_bare() {
    for line in ["range(x)", "y <- range (data$x)", "f(a, range(b))", "if (TRUE) range(x)"] {
        assert!(bare(line, "range"), "{line}");
    }
    assert!(bare("is.na(x)", "is.na"));
}

/// Fork name-matcher.ts:4506: a call through `$`, `@` or `::`, spaces allowed, is not bare.
#[test]
fn calls_through_an_object_or_namespace_are_not_bare() {
    for line in ["obj$range(x)", "self$range(x)", "obj $ range(x)", "x@range(y)", "scales::range(x)", "base:: range(x)"] {
        assert!(!bare(line, "range"), "{line}");
    }
}

/// Fork name-matcher.ts:4505 (`(?<![\w.])`, `exec`): only the first spelling not inside a longer name counts.
#[test]
fn the_first_standalone_spelling_decides() {
    assert!(bare("arrange(x); range(y)", "range"));
    assert!(bare("my.range(x); range(y)", "range"));
    assert!(!bare("obj$range(x); range(y)", "range"));
    assert!(!bare("range <- 1", "range"));
}

/// Fork name-matcher.ts:4502: R `calls` only, named `^[A-Za-z_.][\w.]*$`.
#[test]
fn other_references_are_not_bare() {
    assert!(!bare_as(Language::R, EdgeKind::References, "range(x)", "range"));
    assert!(!bare_as(Language::Python, EdgeKind::Calls, "range(x)", "range"));
    assert!(!bare("1f(x)", "1f"));
    assert!(!bare("`%+%`(a, b)", "%+%"));
}

/// Fork name-matcher.ts:4503-4504: a line the file lacks is not a bare call.
#[test]
fn a_missing_line_is_not_bare() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "range", EdgeKind::Calls.into(), "absent.R", Language::R, 1);
    assert!(!is_bare_r_call(&r, &ctx, &ExactNameMemo::default()));
}
