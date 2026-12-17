// codechi:test rit
use super::go_types_fixture::go_project;
use super::{go_written_type, GoTypeRef};
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn finds_the_project_type_where_go_finds_it() {
    // Fork name-matcher.ts:26070-26104.
    let (ctx, go) = (go_project(), GoMemo::default());
    let r = uref("main", "Flush", EdgeKind::Calls.into(),"main.go", Language::Go, 12);
    let project = |name: &str, dir: &str| Some(Some(GoTypeRef { name: name.into(), dir: dir.into() }));
    let rows = [
        ("qualified project type", "store.Manager", project("Manager", "store")),
        ("pointer with type arguments", "*model.Item[int]", project("Item", "model")),
        ("alias of a project type", "store.Ptr", project("Ptr", "store")),
        ("alias of an outside type", "store.Ctx", Some(None)),
        ("outside package", "http.Flusher", Some(None)),
        ("no import binds the qualifier", "nope.T", Some(None)),
        ("predeclared", "error", Some(None)),
        ("the project package lacks it", "store.Missing", None),
        ("no package declares the bare name", "Local", None),
        ("type literal", "interface{ Flush() }", None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, written, want)| {
            let got = go_written_type(written, &r, &ctx, &go);
            (got != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
