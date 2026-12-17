// codechi:test rit
use crate::name_match::ExactNameMemo;
use super::is_receiver_less_call::is_receiver_less_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

/// Whether the call to `name` written at `name`'s first spelling in `line` (or at `column`) is receiver-less.
fn bare_at(language: Language, kind: EdgeKind, line: &str, name: &str, column: Option<u32>) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main", line);
    let mut r = uref("caller", name, kind.into(), "main", language, 1);
    r.column = column.unwrap_or_else(|| u32::try_from(line.find(name.split('.').next_back().unwrap_or(name)).unwrap_or(0)).unwrap_or(0));
    is_receiver_less_call(&r, &ctx, &ExactNameMemo::default())
}

fn bare(language: Language, line: &str, name: &str) -> bool {
    bare_at(language, EdgeKind::Calls, line, name, None)
}

/// Fork name-matcher.ts:4551-4556: nothing, whitespace, an operator or an opener before the name.
#[test]
fn calls_with_nothing_but_an_operator_before_are_bare() {
    for line in ["foo(x)", "  foo(x)", "x = foo(x)", "g(a, foo(x))", "!foo()", "a && foo<T>()", "foo?.()"] {
        assert!(bare(Language::Javascript, line, "foo"), "{line}");
        assert!(bare(Language::Go, line, "foo"), "{line}");
    }
}

/// Fork name-matcher.ts:4556: a receiver ends in `.`, a word character, `$`, `]` or `)`.
#[test]
fn calls_on_a_receiver_are_not_bare() {
    for line in ["a.foo(x)", "a?.foo(x)", "xs[0] foo()", "$foo()", "renew foo()"] {
        assert!(!bare(Language::Javascript, line, "foo"), "{line}");
        assert!(!bare(Language::Go, line, "foo"), "{line}");
    }
}

/// Fork name-matcher.ts:4561-4563,4582-4585: a keyword before the name starts an expression.
#[test]
fn calls_after_a_keyword_are_bare() {
    for line in ["return foo()", "await foo()", "new foo()", "if foo(x) {", "defer foo()", "go foo()", "for range foo() {"] {
        assert!(bare(Language::Go, line, "foo"), "{line}");
    }
}

/// Fork name-matcher.ts:4557-4560: a `)` closes a statement header in the JS family only.
#[test]
fn a_closing_paren_before_is_bare_only_in_js() {
    assert!(bare(Language::Typescript, "if (open) setOpen()", "setOpen"));
    assert!(bare(Language::Svelte, "for (;;) setOpen()", "setOpen"));
    assert!(!bare(Language::Go, "if (open) setOpen()", "setOpen"));
}

/// Fork name-matcher.ts:4549-4550,4573: a wrapper's tail after the name stands for the opener in the JS family only.
#[test]
fn peeled_callee_tails_count_in_js_only() {
    for line in ["fn!()", "(fn)()", "(fn as F)()", "(fn satisfies F)()"] {
        assert!(bare(Language::Typescript, line, "fn"), "{line}");
        assert!(!bare(Language::Go, line, "fn"), "{line}");
    }
    assert!(!bare(Language::Typescript, "(fn assert)()", "fn"));
    assert!(!bare(Language::Typescript, "fnas()", "fn"));
}

/// Fork name-matcher.ts:4545-4550: the name must be at the column and followed by a call.
#[test]
fn the_name_must_open_a_call_at_the_column() {
    assert!(!bare(Language::Javascript, "fooBar()", "foo"));
    assert!(!bare(Language::Javascript, "foo = 1", "foo"));
    assert!(!bare_at(Language::Javascript, EdgeKind::Calls, "x = foo()", "foo", Some(0)));
}

/// Fork name-matcher.ts:4539-4544: only an undotted `calls` reference on a line the file has.
#[test]
fn other_references_are_not_bare() {
    assert!(!bare_at(Language::Javascript, EdgeKind::References, "foo(x)", "foo", None));
    assert!(!bare(Language::Javascript, "a.foo(x)", "a.foo"));
    let ctx = MemoryContext::default();
    let r = uref("caller", "foo", EdgeKind::Calls.into(), "absent", Language::Javascript, 1);
    assert!(!is_receiver_less_call(&r, &ctx, &ExactNameMemo::default()));
}
