// codechi:test rit
use super::go_declared_value_type;
use super::go_value_fixture::go_value_project;
use crate::driver::go::scope::go_local_decl;
use crate::driver::go::GoMemo;

#[test]
fn a_local_has_the_type_of_the_value_it_is_given() {
    // Fork name-matcher.ts:27431-27457, through goExprType and goReceiverChainType (27132-27429).
    let (ctx, go) = (go_value_project(), GoMemo::default());
    let index = go.scopes.index(&ctx, "main.go").expect("main.go reads");
    let (main, chi) = ("main.go", "chi/mux.go");
    let rows: [(&str, &str, u32, Option<Option<(&str, &str)>>); 17] = [
        ("c, err := f(): f's first result", "c", 38, Some(Some(("*T", main)))),
        ("c, err := f(): f's second result", "err", 38, Some(Some(("error", main)))),
        ("_, cli := newClient(): the second result", "cli", 38, Some(Some(("*chi.Mux", main)))),
        ("an imported package's call", "r", 38, Some(Some(("*Mux", chi)))),
        ("an imported package's composite literal", "x", 38, Some(Some(("chi.Route", main)))),
        ("a chain of method calls", "h", 38, Some(Some(("*Mux", chi)))),
        ("an assertion", "fl", 38, Some(Some(("http.Flusher", main)))),
        ("an outside package's call", "e", 38, Some(None)),
        ("the address of a composite literal", "p", 38, Some(Some(("*T", main)))),
        ("a field of an element of a parameter", "k", 38, Some(Some(("[]*T", main)))),
        ("an element of a field", "route", 38, Some(Some(("Route", chi)))),
        ("a func-typed field's first result", "hr", 38, Some(Some(("*Route", chi)))),
        ("a func-typed field's second result", "herr", 38, Some(Some(("error", chi)))),
        ("a package-level variable", "q", 38, Some(Some(("*T", main)))),
        ("for _, v := range xs: an element", "v", 35, Some(Some(("T", main)))),
        ("a parameter: its written type", "xs", 38, Some(Some(("[]T", main)))),
        ("an untyped constant", "b", 38, None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, name, line, want)| {
            let got = go_local_decl(&index, name, *line, 1)
                .and_then(|decl| go_declared_value_type(&decl, main, &index, &ctx, &go, 0));
            let got = got.as_ref().map(|t| t.as_ref().map(|t| (t.text.as_str(), t.file.as_str())));
            (got != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_generic_function_s_local_keeps_its_type_parameters() {
    // Fork name-matcher.ts:27705-27754: `V` of `func Keep[V any]` is no package's type.
    let (ctx, go) = (go_value_project(), GoMemo::default());
    let index = go.scopes.index(&ctx, "main.go").expect("main.go reads");
    let decl = go_local_decl(&index, "kept", 43, 1).expect("kept is declared");
    let got = go_declared_value_type(&decl, "main.go", &index, &ctx, &go, 0).flatten().expect("a type");
    assert_eq!(got.text, "V");
    assert_eq!(got.params.as_deref().and_then(|p| p.get("V")).map(String::as_str), Some("any"));
}
