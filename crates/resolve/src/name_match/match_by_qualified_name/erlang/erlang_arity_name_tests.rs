// codechi:test rit
use super::erlang_arity_name::erlang_arity_name;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, ReferenceKind};

// Fork name-matcher.ts:32726-32733.
#[test]
fn erlang_arity_name_accepts_calls_and_references_and_the_last_slash() {
    for kind in [EdgeKind::Calls, EdgeKind::References] {
        let r = uref(
            "caller",
            "a/f/12",
            kind.into(),
            "a.erl",
            Language::Erlang,
            1,
        );
        assert_eq!(erlang_arity_name(&r), Some(("a/f", "12")));
    }
}

// Fork name-matcher.ts:32726-32733.
#[test]
fn erlang_arity_name_rejects_qualified_other_language_and_other_kind() {
    for (name, language, kind) in [
        (
            "m::f/1",
            Language::Erlang,
            ReferenceKind::Edge(EdgeKind::Calls),
        ),
        (
            "f/1",
            Language::Python,
            ReferenceKind::Edge(EdgeKind::Calls),
        ),
        ("f/1", Language::Erlang, ReferenceKind::FunctionRef),
    ] {
        let r = uref("caller", name, kind, "a.erl", language, 1);
        assert_eq!(erlang_arity_name(&r), None);
    }
}

// Fork name-matcher.ts:32731.
#[test]
fn erlang_arity_name_requires_a_name_and_one_to_three_ascii_decimals() {
    for name in ["/1", "f/", "f/1234", "f/x", "f/١"] {
        let r = uref(
            "caller",
            name,
            EdgeKind::Calls.into(),
            "a.erl",
            Language::Erlang,
            1,
        );
        assert_eq!(erlang_arity_name(&r), None);
    }
}
