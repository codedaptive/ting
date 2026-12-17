// codechi:test rit
use super::erlang_existence_name::erlang_existence_name;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

// Fork index.ts:1876-1878.
#[test]
fn erlang_existence_name_strips_one_to_three_ascii_decimals() {
    for (input, expected) in [("f/1", "f"), ("m::f/12", "m::f"), ("f/999", "f")] {
        let r = uref(
            "caller",
            input,
            EdgeKind::Calls.into(),
            "a.erl",
            Language::Erlang,
            1,
        );
        assert_eq!(erlang_existence_name(&r), expected);
    }
}

// Fork index.ts:1876-1878.
#[test]
fn erlang_existence_name_keeps_nonmatching_suffixes() {
    for input in ["f/1234", "f/", "f/x", "f/١"] {
        let r = uref(
            "caller",
            input,
            EdgeKind::Calls.into(),
            "a.erl",
            Language::Erlang,
            1,
        );
        assert_eq!(erlang_existence_name(&r), input);
    }
}

// Fork index.ts:1876-1878.
#[test]
fn erlang_existence_name_leaves_other_languages_unchanged() {
    let r = uref(
        "caller",
        "f/1",
        EdgeKind::Calls.into(),
        "a.py",
        Language::Python,
        1,
    );
    assert_eq!(erlang_existence_name(&r), "f/1");
}
