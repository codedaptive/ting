// codechi:test rit
use super::go_asserted_local_type;
use super::go_value_fixture::go_value_project;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn a_local_bound_from_a_whole_assertion_has_the_asserted_type() {
    // Fork name-matcher.ts:26135-26172, 26595-26614.
    let (ctx, go) = (go_value_project(), GoMemo::default());
    let rows = [
        ("v := w.(http.Flusher)", "fl", Some("http.Flusher")),
        ("the assertion is not the whole value", "a", None),
        ("a parameter", "w", None),
        ("a local given a call's value", "r", None),
    ];
    let mut r = uref("run", "Flush", EdgeKind::Calls.into(), "main.go", Language::Go, 38);
    r.column = 1;
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, name, want)| {
            let got = go_asserted_local_type(name, &r, &ctx, &go);
            (got.as_deref() != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
