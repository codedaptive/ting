// codechi:test rit
use super::go_declared_type_package;
use super::go_types_fixture::go_project;
use crate::driver::go::GoMemo;

#[test]
fn names_the_package_a_spelling_declares_its_type_in() {
    // Fork name-matcher.ts:25861-25878.
    let (ctx, go) = (go_project(), GoMemo::default());
    let rows = [
        ("bare pointer in its own package", Some("*Store"), "store/store.go", Some("store")),
        ("bare name at the root", Some("Manager"), "main.go", Some(".")),
        ("no identifier first", Some("[]int"), "store/store.go", Some("store")),
        ("qualified project type", Some("store.Manager"), "main.go", Some("store")),
        ("blanks and a reference", Some("& store . Manager"), "main.go", Some("store")),
        ("outside package", Some("http.Header"), "main.go", None),
        ("no import binds the qualifier", Some("nope.X"), "main.go", None),
        ("empty", Some(""), "main.go", None),
        ("no spelling", None, "main.go", None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, raw, file, want)| {
            let got = go_declared_type_package(*raw, file, &ctx, &go);
            (got.as_deref() != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
