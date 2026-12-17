// codechi:test zit
//! Sibling tests for `is_literal_receiver`: the pinned LITERAL_RECEIVER_TYPES (e338c283 tree-sitter.ts:455-470).

use super::is_literal_receiver;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;

// tree-sitter.ts:455-470: every string kind the grammars write is a literal receiver.
#[test]
fn every_pinned_string_kind_is_a_literal() {
    for kind in [
        "string",
        "string_literal",
        "interpreted_string_literal",
        "raw_string_literal",
        "template_string",
        "concatenated_string",
        "formatted_string",
        "f_string",
        "line_string_literal",
        "string_content",
        "heredoc_body",
    ] {
        assert!(is_literal_receiver(kind), "{kind}");
    }
}

// tree-sitter.ts:455-470: every number kind is a literal receiver.
#[test]
fn every_pinned_number_kind_is_a_literal() {
    for kind in [
        "number",
        "number_literal",
        "integer",
        "integer_literal",
        "float",
        "float_literal",
        "int_literal",
        "decimal_integer_literal",
        "real_literal",
    ] {
        assert!(is_literal_receiver(kind), "{kind}");
    }
}

// tree-sitter.ts:455-470: chars, runes, regexes, booleans and null-likes are literal receivers.
#[test]
fn every_pinned_scalar_kind_is_a_literal() {
    for kind in [
        "char_literal",
        "character_literal",
        "rune_literal",
        "regex",
        "regex_literal",
        "true",
        "false",
        "boolean_literal",
        "bool_literal",
        "none",
        "null",
        "nil",
        "nil_literal",
        "null_literal",
        "undefined",
    ] {
        assert!(is_literal_receiver(kind), "{kind}");
    }
}

// tree-sitter.ts:455-470: collection literals are literal receivers.
#[test]
fn every_pinned_collection_kind_is_a_literal() {
    for kind in [
        "list",
        "list_literal",
        "array",
        "array_literal",
        "array_creation_expression",
        "dictionary",
        "dict_literal",
        "object",
        "tuple",
        "set",
    ] {
        assert!(is_literal_receiver(kind), "{kind}");
    }
}

// tree-sitter.ts:455-470: names, calls and member chains are receivers the resolver can type, not literals.
#[test]
fn a_name_call_or_member_receiver_is_not_a_literal() {
    for kind in [
        "identifier",
        "call_expression",
        "member_expression",
        "this",
        "string_fragment",
        "object_creation_expression",
    ] {
        assert!(!is_literal_receiver(kind), "{kind}");
    }
}

// tree-sitter.ts:455-470, 6383-6385: Python's `", ".join(x)` is called on a `string` receiver, a literal.
#[test]
fn a_python_string_receiver_is_a_literal() {
    let source = "\", \".join(x)\n";
    with_syntax("python", source, |root| {
        let attribute = find(root, "attribute").expect("the call's callee is an attribute");
        let receiver = attribute.child_by_field_name("object").expect("the attribute has an object");
        assert!(is_literal_receiver(receiver.kind()));
    });
}
