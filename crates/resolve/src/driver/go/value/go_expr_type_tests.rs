// codechi:test rit
use super::go_expr_type;
use super::go_value_fixture::go_value_project;
use crate::driver::go::GoMemo;

#[test]
fn an_expression_at_package_level_has_its_value_s_type() {
    // Fork name-matcher.ts:27367-27429: no index, so no local is seen.
    let (ctx, go) = (go_value_project(), GoMemo::default());
    let rows = [
        ("r := chi.NewRouter()", "chi.NewRouter()", Some(Some(("*Mux", "chi/mux.go")))),
        ("x := pkg.T{}", "chi.Route{}", Some(Some(("chi.Route", "main.go")))),
        ("an outside package's call", "errors.New(\"x\")", Some(None)),
        ("make(T, …)", "make([]T, 0)", Some(Some(("[]T", "main.go")))),
        ("new(T)", "new(T)", Some(Some(("*T", "main.go")))),
        ("a pointer's target", "*root", Some(Some(("T", "main.go")))),
        ("a conversion to a project type", "T(x)", Some(Some(("T", "main.go")))),
        ("a name no package declares", "missing", None),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(label, expr, want)| {
            let got = go_expr_type(expr, 0, "main.go", None, &ctx, &go, 0, 0);
            let got = got.as_ref().map(|t| t.as_ref().map(|t| (t.text.as_str(), t.file.as_str())));
            (got != *want).then(|| format!("{label}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
