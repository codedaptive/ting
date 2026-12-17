// codechi:test zut
//! `split_parameters` splits a parameter list into its items.

use super::split_parameters::split_parameters;

// Fork dart-local-scope.ts:277-299: the optional group's items join the list's.
#[test]
fn zit_optional_group_items_are_items() {
    let items: Vec<&[u8]> = vec![b"Ref ref", b"required this.create", b" int count = 0"];
    assert_eq!(split_parameters(b"Ref ref, {required this.create, int count = 0}"), items);
}

// Fork dart-local-scope.ts:288-292: commas inside a nested group do not split.
#[test]
fn zit_nested_commas_do_not_split() {
    let items: Vec<&[u8]> = vec![b"void cb(int a, int b)", b" x"];
    assert_eq!(split_parameters(b"void cb(int a, int b), x"), items);
}

// Fork dart-local-scope.ts:291,297: blank items are dropped.
#[test]
fn zit_blank_items_are_dropped() {
    let items: Vec<&[u8]> = vec![b"a", b" b"];
    assert_eq!(split_parameters(b"a, , b,"), items);
}
