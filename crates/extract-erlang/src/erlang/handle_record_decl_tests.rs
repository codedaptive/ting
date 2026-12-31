// codechi:test zut
use super::test_support::*;
use ::shared::EdgeKind;

#[test]
fn zut_record_types_and_default_values_are_consumed_and_fields_keep_optional_flags_unset() {
    let result = run("-module(m). -record(r, {x = build() :: term()}).");
    let field = named(&result, "x");
    assert_eq!(field.qualified_name, "m::r::x");
    assert!(field.signature.is_none() && field.is_static.is_none() && field.is_exported.is_none());
    assert!(references(&result, EdgeKind::Calls).is_empty());
}

// The walker's tree is UTF-16: the comment above the record is still its docstring, text intact, after
// non-ASCII text earlier in the file.
#[test]
fn zut_a_record_after_non_ascii_text_keeps_the_comment_above_it_as_docstring() {
    let result = run("-module(m).\n%% Grüße für r.\n-record(r, {x}).\n");
    assert_eq!(named(&result, "r").docstring.as_deref(), Some("Grüße für r."));
}
