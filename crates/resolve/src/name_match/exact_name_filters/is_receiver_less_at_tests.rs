// codechi:test zut
use super::is_receiver_less_at::is_receiver_less_at;
use ::shared::Language;

/// Fork name-matcher.ts:4545-4547: the name must be written at the byte given, not elsewhere on the line.
#[test]
fn the_name_is_read_at_the_given_byte() {
    assert!(is_receiver_less_at("x = foo()", 4, "foo", Language::Go));
    assert!(!is_receiver_less_at("x = foo()", 0, "foo", Language::Go));
    assert!(!is_receiver_less_at("x = foo()", 5, "foo", Language::Go));
}

/// Fork name-matcher.ts:4567 (`CALL_OPENER`): `(`, `<` or an optional call's `?.(` opens the call, spaces allowed.
#[test]
fn a_call_opener_follows_the_name() {
    for line in ["foo(x)", "foo (x)", "foo<T>()", "foo?.()", "foo ?. (x)"] {
        assert!(is_receiver_less_at(line, 0, "foo", Language::Go), "{line}");
    }
    for line in ["foo", "foo = 1", "foo?.bar()", "foo.bar()"] {
        assert!(!is_receiver_less_at(line, 0, "foo", Language::Go), "{line}");
    }
}

/// Fork name-matcher.ts:4551-4563: a receiver's tail before the name makes it a member call, unless the word there is
/// one of `BARE_CALL_KEYWORDS`.
#[test]
fn what_precedes_the_name_decides() {
    assert!(is_receiver_less_at("v := Walk(n)", 5, "Walk", Language::Go));
    assert!(is_receiver_less_at("defer Walk(n)", 6, "Walk", Language::Go));
    assert!(!is_receiver_less_at("ast.Walk(n)", 4, "Walk", Language::Go));
    assert!(!is_receiver_less_at("xs[0]Walk(n)", 5, "Walk", Language::Go));
    assert!(!is_receiver_less_at("deferred Walk(n)", 9, "Walk", Language::Go));
}

/// Fork name-matcher.ts:4549-4550,4557-4560: the JS-family allowances (a `)` before, a wrapper's tail after) follow
/// the language passed.
#[test]
fn js_allowances_follow_the_language() {
    assert!(is_receiver_less_at("if (open) setOpen()", 10, "setOpen", Language::Typescript));
    assert!(!is_receiver_less_at("if (open) setOpen()", 10, "setOpen", Language::Go));
    assert!(is_receiver_less_at("(fn)()", 1, "fn", Language::Javascript));
    assert!(!is_receiver_less_at("(fn)()", 1, "fn", Language::Go));
}
