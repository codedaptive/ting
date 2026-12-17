// codechi:test rit
use super::go_types_fixture::go_project;
use super::is_go_outside_type;
use crate::driver::go::GoMemo;

#[test]
fn a_type_written_through_an_outside_import_is_outside() {
    // Fork name-matcher.ts:3240-3247.
    let (ctx, go) = (go_project(), GoMemo::default());
    let rows = [
        (Some("*http.Request"), true),
        (Some("& context.Context"), true),
        (Some("store.Manager"), false),
        (Some("ext.T"), false),
        (Some("Manager"), false),
        (None, false),
    ];
    let failures: Vec<_> = rows
        .iter()
        .filter(|(written, want)| is_go_outside_type(*written, "main.go", &ctx, &go) != *want)
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
