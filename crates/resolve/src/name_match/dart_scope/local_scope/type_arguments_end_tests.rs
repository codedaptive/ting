// codechi:test zut
//! `type_arguments_end` finds where a type-argument list closes.

use super::type_arguments_end::type_arguments_end;

// Fork dart-local-scope.ts:661-669: a list closes at its matching `>`, nested lists and function types inside.
#[test]
fn zit_type_argument_lists_close() {
    assert_eq!(type_arguments_end(b"List<int> x", 4), Some(8));
    assert_eq!(type_arguments_end(b"Map<String, List<int>>", 3), Some(21));
    assert_eq!(type_arguments_end(b"<T Function(int)>", 0), Some(16));
}

// Fork dart-local-scope.ts:673: an operator inside means a comparison, not a list.
#[test]
fn zit_comparisons_are_not_lists() {
    assert_eq!(type_arguments_end(b"a < b && c > d", 2), None);
    assert_eq!(type_arguments_end(b"a < b;", 2), None);
}

// Fork dart-local-scope.ts:669: a `>` closing the list inside an open group is not one.
#[test]
fn zit_unbalanced_group_is_not_a_list() {
    assert_eq!(type_arguments_end(b"<a(b>)", 0), None);
}
