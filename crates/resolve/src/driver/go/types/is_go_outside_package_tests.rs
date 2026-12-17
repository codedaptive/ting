// codechi:test rit
use super::go_types_fixture::go_project;
use super::is_go_outside_package;
use crate::driver::go::GoMemo;

#[test]
fn only_an_import_of_a_package_outside_the_project_is_outside() {
    // Fork name-matcher.ts:3235-3238, 3264-3268.
    let (ctx, go) = (go_project(), GoMemo::default());
    let rows = [
        ("standard library", "context", true),
        ("standard library path", "http", true),
        ("a project package", "store", false),
        ("an unmapped internal package", "ext", false),
        ("no import binds it", "nope", false),
    ];
    let failures: Vec<&str> = rows
        .iter()
        .filter(|(_, name, want)| is_go_outside_package(name, "main.go", &ctx, &go) != *want)
        .map(|(label, ..)| *label)
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
