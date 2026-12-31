// codechi:test rit
use std::collections::HashMap;
use std::rc::Rc;

use super::go_named_type_decls;
use super::go_types_fixture::go_project;
use super::GoTypeText;
use crate::driver::go::GoMemo;

#[test]
fn finds_the_declarations_a_named_type_means() {
    // Fork name-matcher.ts:27102-27130.
    let (ctx, go) = (go_project(), GoMemo::default());
    let params = Some(Rc::new(HashMap::from([("T".to_string(), "any".to_string())])));
    let found = |name: &str, dir: &str, id: &str| Some(Some((name.to_string(), dir.to_string(), vec![id.to_string()])));
    let rows = [
        ("qualified project type", "store.Manager", "main.go", found("Manager", "store", "manager")),
        ("with type arguments", "model.Item[int]", "main.go", found("Item", "model", "item")),
        ("bare in its own package", "Base", "store/store.go", found("Base", "store", "base")),
        ("type parameter", "T", "main.go", None),
        ("predeclared", "string", "main.go", Some(None)),
        ("outside package", "http.Header", "main.go", Some(None)),
        ("unmapped internal package", "ext.T", "main.go", None),
        ("no import binds the qualifier", "nope.T", "main.go", None),
        ("the project package lacks it", "store.Missing", "main.go", None),
        ("not a named type", "[]store.Manager", "main.go", None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, text, file, want)| {
            let t = GoTypeText { text: text.to_string(), file: file.to_string(), params: params.clone() };
            let got = go_named_type_decls(&t, &ctx, &go)
                .map(|d| d.map(|(r, nodes)| (r.name, r.dir, nodes.into_iter().map(|n| n.id).collect::<Vec<_>>())));
            (got != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
