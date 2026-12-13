//! Contract tests for calls read from Rust macro bodies.

use extract_rust_calls::read_rust_macro_calls;

fn assert_names(source: &str, expected: &[&str]) {
    let mut actual: Vec<_> = read_rust_macro_calls(source)
        .into_iter()
        .map(|call| call.name)
        .collect();
    let mut expected = expected.to_vec();
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected, "source: {source}");
}

#[test]
fn ignores_literal_receivers() {
    for source in [
        "m!(\"hi\".len())",
        "m!(r#\"hi\"#.len())",
        "m!(b\"hi\".len())",
        "m!('x'.is_ascii())",
        "m!(42.to_string())",
        "m!(true.then())",
        "m!(false.then())",
    ] {
        assert_names(source, &[]);
    }
}

#[test]
fn reads_nested_macros_at_all_depths_and_all_delimiters() {
    for source in [
        "m!(f())",
        "m![f()]",
        "m!{f()}",
        "a::m!(f())",
        "fn f() { m!(f()); }",
        "static X: () = m!(f());",
    ] {
        assert_names(source, &["f"]);
    }
    assert_names(
        "m!(assert!(matches!(v.kind(), Kind::A(x) if x.ok())));",
        &["v.kind", "x.ok"],
    );
    assert_names("m!(format!(\"{}\", vec![f(x)]));", &["f"]);
    assert_names("f(); fn g() { outside(); }", &[]);
}

#[test]
fn reads_call_at_256_bracket_levels() {
    let source = format!(
        "fn f() {{ m!({}g(){}); }}",
        "(".repeat(253),
        ")".repeat(253)
    );
    assert_names(&source, &["g"]);
}

#[test]
fn skips_calls_at_257_bracket_levels() {
    let source = format!(
        "fn f() {{ m!({}g(){}); }}",
        "(".repeat(254),
        ")".repeat(254)
    );
    assert_names(&source, &[]);
}

#[test]
fn reads_each_macro_rule_transcriber_and_repetition_not_patterns() {
    assert_names(
        "macro_rules! m { (fake(x)) => { first() }; (other(y)) => { $( second($y); )* }; }",
        &["first", "second"],
    );
}

#[test]
fn ignores_metavariable_receiver_and_callee_but_reads_arguments() {
    assert_names(
        "m!($o.m(inner()); $f(other()); $crate::f())",
        &["inner", "other", "crate::f"],
    );
}

#[test]
fn ignores_attributes_and_reads_other_calls() {
    assert_names(
        "m!(#[cfg(test)] fn f() { real(); } #![allow(dead_code)] real2());",
        &["real", "real2"],
    );
    assert_names("#[cfg(test)] #![allow(dead_code)]", &[]);
}

#[test]
fn ignores_definition_names_but_reads_bodies() {
    for source in [
        "m!(fn helper(x: u8) { real(); })",
        "m!(struct Helper(u8); real();)",
        "m!(enum Helper { A } real();)",
        "m!(union Helper { a: u8 } real();)",
        "m!(trait Helper { fn member(); } real();)",
        "m!(mod Helper { real(); })",
        "m!(type Helper = u8; real();)",
        "m!(impl Helper { fn member() { real(); } })",
    ] {
        assert_names(source, &["real"]);
    }
}

#[test]
fn ignores_patterns_but_reads_expression_constructors() {
    for source in [
        "m!(if let Some(c) = o {})",
        "m!(let Foo(a) = b;)",
        "m!(match v { Ok(v) => 1 })",
        "m!(match v { Ok(v) | Err(v) => 1 })",
    ] {
        assert_names(source, &[]);
    }
    assert_names("m!(Some(1) == other())", &["Some", "other"]);
    assert_names("m!(Some(1) || other())", &["Some", "other"]);
    assert_names("m!(let Foo(inner()) = value;)", &[]);
}

#[test]
fn ignores_matches_patterns_but_reads_scrutinee_and_guard() {
    assert_names(
        "m!(matches!(v.kind(), Kind::A(x) | Kind::B(_) if x.ok()))",
        &["v.kind", "x.ok"],
    );
    assert_names("matches!(v, Kind::A(x) | Kind::B(_))", &[]);
}


mod traits;
mod patterns;
mod arms;

#[test]
fn unmatched_delimiters_keep_the_readable_calls() {
    assert_names(") m!(first(); second(", &["first", "second"]);
    assert_names("m!(before(); g::<u8 unfinished())", &["before"]);
}
