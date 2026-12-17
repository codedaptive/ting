// codechi:test zit
use super::{blank_go_code, go_local_decl, read_go_scopes, GoDeclKind, GoScopeIndex};

fn scopes(src: &str) -> GoScopeIndex {
    read_go_scopes(&blank_go_code(src))
}

#[test]
fn client_go_init_function_literal_is_a_local() {
    // Fork name-matcher.ts:3401-3406.
    let index = scopes("func f() {\n init := func(t *testing.T) {}\n init(t)\n}\n");
    let decl = go_local_decl(&index, "init", 3, 1).unwrap();
    assert!(matches!(decl.kind, GoDeclKind::Local));
}

#[test]
fn parameter_is_bound_only_in_its_function_body() {
    // Fork name-matcher.ts:3518-3526, 3688-3691.
    let index = scopes("func f(p int) {\n use(p)\n}\nfunc g() {\n use(p)\n}\n");
    assert!(matches!(go_local_decl(&index, "p", 2, 1).unwrap().kind, GoDeclKind::Param));
    assert!(go_local_decl(&index, "p", 5, 1).is_none());
}

#[test]
fn receiver_is_bound_in_its_method() {
    // Fork name-matcher.ts:3518-3526, 3570-3576, 3688-3691.
    let index = scopes("func (r *Thing) run() {\n use(r)\n}\n");
    assert!(matches!(go_local_decl(&index, "r", 2, 1).unwrap().kind, GoDeclKind::Param));
}

#[test]
fn short_declaration_binds_both_names_after_the_statement() {
    // Fork name-matcher.ts:3450-3481, 3700-3713.
    let index = scopes("func f() {\n use(a, b)\n a, b := f()\n use(a, b)\n}\n");
    for name in ["a", "b"] {
        assert!(go_local_decl(&index, name, 2, 1).is_none());
        assert!(go_local_decl(&index, name, 3, 10).is_none());
        assert!(matches!(go_local_decl(&index, name, 4, 1).unwrap().kind, GoDeclKind::Local));
    }
}

#[test]
fn header_binding_covers_if_and_else_but_not_after() {
    // Fork name-matcher.ts:3466-3468, 3662-3681, 3696-3698.
    let index = scopes("func f() {\n if err := x(); err != nil {\n  use(err)\n } else {\n  use(err)\n }\n use(err)\n}\n");
    for line in [3, 5] {
        assert!(matches!(go_local_decl(&index, "err", line, 2).unwrap().kind, GoDeclKind::Header));
    }
    assert!(go_local_decl(&index, "err", 7, 1).is_none());
}

#[test]
fn case_binding_ends_at_the_next_case() {
    // Fork name-matcher.ts:3468, 3700-3709.
    let index = scopes("func f() {\n select {\n case v := <-ch:\n  use(v)\n case <-done:\n  use(v)\n }\n}\n");
    assert!(matches!(go_local_decl(&index, "v", 4, 2).unwrap().kind, GoDeclKind::Case));
    assert!(go_local_decl(&index, "v", 6, 2).is_none());
}

#[test]
fn package_variable_is_not_local() {
    // Fork name-matcher.ts:3693-3695.
    let index = scopes("var x int\nfunc f() {\n use(x)\n}\n");
    assert!(go_local_decl(&index, "x", 3, 1).is_none());
}

#[test]
fn composite_literal_records_qualified_type() {
    // Fork name-matcher.ts:3469-3475.
    let index = scopes("func f() {\n x := &pkg.T{}\n use(x)\n}\n");
    assert_eq!(go_local_decl(&index, "x", 3, 1).unwrap().type_.as_deref(), Some("pkg.T"));
}

#[test]
fn qualified_call_records_value_package() {
    // Fork name-matcher.ts:3476.
    let index = scopes("func f() {\n c := clocktesting.NewFakeClock()\n use(c)\n}\n");
    assert_eq!(go_local_decl(&index, "c", 3, 1).unwrap().from.as_deref(), Some("clocktesting"));
}

#[test]
fn var_records_its_written_type() {
    // Fork name-matcher.ts:3485-3498.
    let index = scopes("func f() {\n var o refresh.Options\n use(o)\n}\n");
    assert_eq!(go_local_decl(&index, "o", 3, 1).unwrap().type_.as_deref(), Some("refresh.Options"));
}

#[test]
fn grouped_parameters_share_the_written_type() {
    // Fork name-matcher.ts:3599-3629.
    let index = scopes("func f(a, b int, c string) {\n use(a, b, c)\n}\n");
    for name in ["a", "b"] {
        assert_eq!(go_local_decl(&index, name, 2, 1).unwrap().type_.as_deref(), Some("int"));
    }
    assert_eq!(go_local_decl(&index, "c", 2, 1).unwrap().type_.as_deref(), Some("string"));
}

#[test]
fn unnamed_parameter_types_declare_no_names() {
    // Fork name-matcher.ts:3599-3629.
    let index = scopes("func f(int, pkg.T) {\n use(int, pkg, T)\n}\n");
    for name in ["int", "pkg", "T"] {
        assert!(go_local_decl(&index, name, 2, 1).is_none());
    }
}

#[test]
fn function_type_inside_slice_declares_no_parameter() {
    // Fork name-matcher.ts:3518-3519.
    let index = scopes("var fs []func(x int)\nfunc f() {\n use(x)\n}\n");
    assert!(go_local_decl(&index, "x", 3, 1).is_none());
}

#[test]
fn comment_and_string_contents_do_not_declare_names() {
    // Fork name-matcher.ts:3721-3761, 3450-3481.
    let index = scopes("func f() {\n // ghost := f()\n s := \"phantom := f()\"\n use(ghost, phantom, s)\n}\n");
    assert!(go_local_decl(&index, "ghost", 4, 1).is_none());
    assert!(go_local_decl(&index, "phantom", 4, 1).is_none());
}

#[test]
fn column_is_a_byte_offset_on_the_one_based_line() {
    // Fork name-matcher.ts:3359-3370, with this port's byte-column contract.
    let index = scopes("func f() {\n _ = \"é\"; x := f(); use(x)\n}\n");
    assert!(go_local_decl(&index, "x", 2, 18).is_none());
    assert!(go_local_decl(&index, "x", 2, 21).is_some());
}
