use super::assert_names;

#[test]
fn ignores_routes_and_catchers_with_or_without_path_prefix() {
    for source in [
        "routes![handler()]",
        "catchers![handler()]",
        "rocket::routes![handler()]",
        "rocket::catchers![handler()]",
        "m!(routes![handler()])",
    ] {
        assert_names(source, &[]);
    }
}

#[test]
fn match_guards_and_bodies_exclude_pattern_constructors() {
    assert_names(
        "m!(match o { Some(x) if c(x) => h(), None => i() })",
        &["c", "h", "i"],
    );
    assert_names(
        "m!(match p { (Some(a), _) => j(a), _ => k() })",
        &["j", "k"],
    );
    assert_names("m!(match v { A(x) | B(x) => f(x), _ => {} })", &["f"]);
}

#[test]
fn skips_qualified_let_pattern() {
    assert_names("m!(let Foo::Bar(a) = b();)", &["b"]);
}

#[test]
fn reads_calls_before_assignment_and_pipe() {
    assert_names("m!(Some(g()) = o)", &["Some", "g"]);
    assert_names("m!(A(g()) | B)", &["A", "g"]);
}

#[test]
fn skips_enum_variant_fields_but_reads_function_body() {
    assert_names(
        "macro_rules! m { () => { enum E { A(u8), B(String) } fn f() { g() } }; }",
        &["g"],
    );
}

#[test]
fn reads_all_arguments_of_locally_defined_matches_macro() {
    assert_names(
        "macro_rules! matches { () => {} } fn f() { matches!(name, pat(), Options::default()); }",
        &["pat", "Options::default"],
    );
}

#[test]
fn keyword_before_absolute_std_matches_reads_no_pattern_call() {
    assert_names(
        "macro_rules! matches { ($e:expr) => { $e } } fn f(o: Option<u8>) -> bool { return ::core::matches!(o, Some(_)) }",
        &[],
    );
    assert_names(
        "macro_rules! matches { ($e:expr) => { $e } } fn f(o: Option<u8>) { if ::std::matches!(o, Some(_)) {} }",
        &[],
    );
}

#[test]
fn std_matches_reads_generic_argument_before_top_level_comma() {
    assert_names("matches!(f::<A, B>(), Some(_))", &["f"]);
}

#[test]
fn text_in_comments_and_literals_does_not_shadow_matches() {
    assert_names(
        "// macro_rules! matches {}\nmatches!(f(), Some(g()))",
        &["f"],
    );
    assert_names(
        "m!(\"macro_rules! matches {}\"); matches!(f(), Some(g()))",
        &["f"],
    );
}

#[test]
fn reads_const_block_inside_turbofish() {
    assert_names("m!(f::<{ g() }>())", &["f", "g"]);
}
