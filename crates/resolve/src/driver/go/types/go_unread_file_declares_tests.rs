// codechi:test rit
use super::go_types_fixture::go_project;
use super::go_unread_file_declares;
use crate::driver::go::GoMemo;

#[test]
fn only_a_method_an_unread_file_of_the_package_declares_counts() {
    // Fork name-matcher.ts:27032-27038.
    let (ctx, go) = (go_project(), GoMemo::default());
    let rows = [
        ("declared in the unread file", "Manager", "String", "store", true),
        ("declared in an unread test file only", "Manager", "Close", "store", false),
        ("declared in no unread file", "Manager", "Reset", "store", false),
        ("the package has no unread file", "Item", "Save", "model", false),
    ];
    let failures: Vec<&str> = rows
        .iter()
        .filter(|(_, ty, method, dir, want)| go_unread_file_declares(ty, method, dir, &ctx, &go) != *want)
        .map(|(label, ..)| *label)
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
