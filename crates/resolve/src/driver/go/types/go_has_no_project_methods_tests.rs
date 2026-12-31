// codechi:test rit
use super::go_has_no_project_methods;
use super::go_types_fixture::go_project;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn outside_predeclared_and_outside_aliases_have_no_project_methods() {
    // Fork name-matcher.ts:3250-3262.
    let (ctx, go) = (go_project(), GoMemo::default());
    let r = uref("main", "w", EdgeKind::References.into(),"main.go", Language::Go, 12);
    let rows = [
        ("outside type", "http.ResponseWriter", true),
        ("alias of an outside type", "store.Ctx", true),
        ("predeclared", "error", true),
        ("project type", "store.Manager", false),
        ("no import binds the qualifier", "nope.T", false),
        ("unmapped internal package", "ext.T", false),
    ];
    let failures: Vec<&str> = rows
        .iter()
        .filter(|(_, named, want)| go_has_no_project_methods(named, &r, &ctx, &go) != *want)
        .map(|(label, ..)| *label)
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
