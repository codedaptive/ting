// codechi:test zut
//! `blank_type_arguments` blanks type-argument lists.

use super::blank_type_arguments::blank_type_arguments;

// Fork dart-local-scope.ts:640-658: a list glued to a name, and one before `[`, are blanked.
#[test]
fn zit_type_argument_lists_are_blanked() {
    assert_eq!(blank_type_arguments(b"List<int> x = <int>[];"), b"List      x =      [];");
    assert_eq!(blank_type_arguments(b"f <T>(x)"), b"f    (x)");
}

// Fork dart-local-scope.ts:649: a comparison, and a spaced `<` followed by nothing that opens, stay.
#[test]
fn zit_comparisons_stay() {
    assert_eq!(blank_type_arguments(b"if (a < b && c > d)"), b"if (a < b && c > d)");
    assert_eq!(blank_type_arguments(b"x = a <b> c;"), b"x = a <b> c;");
}

// Fork dart-local-scope.ts:650: newlines inside a list are kept.
#[test]
fn zit_newlines_are_kept() {
    assert_eq!(blank_type_arguments(b"Map<String,\n int>"), b"Map        \n     ");
}
