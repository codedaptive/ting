// codechi:test zut
//! Contract tests for calls read from Rust macro bodies.

use super::read_rust_macro_calls;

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
fn reads_function_paths_and_turbofish() {
    for (source, expected) in [
        ("m!(f())", "f"),
        ("m!(a::b::f())", "a::b::f"),
        ("m!(Vec::<u8>::with_capacity(1))", "Vec::with_capacity"),
        ("m!(a::<u8>::b::<u16>())", "a::b"),
        ("m!($crate::x::f())", "crate::x::f"),
        ("m!(Self::f())", "Self::f"),
        ("m!(super::f())", "super::f"),
        ("m!(crate::f())", "crate::f"),
    ] {
        assert_names(source, &[expected]);
    }
}

#[test]
fn reads_method_receivers_and_chain_names() {
    for (source, expected) in [
        ("m!(x.m())", "x.m"),
        ("m!(x.m::<u8>())", "x.m"),
        ("m!(self.m())", "self.m"),
        ("m!(self.f.m())", "self.f.m"),
        ("m!(x.a.b.m())", "x.a.b.m"),
        ("m!(x.0.m())", "x.0.m"),
        (
            "m!(x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.last())",
            "x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.last",
        ),
        ("m!(x.a.b.c.d.e.f.g.h.i.j.k.l.m.n.o.p.q.last())", "last"),
    ] {
        assert_names(source, &[expected]);
    }
    assert_names("m!(x.a.b().m())", &["x.a.b", "x.a.b().m"]);
    assert_names(
        "m!(self.store().put().get())",
        &["self.store", "self.store().put", "self.store().put().get"],
    );
    assert_names(
        "m!(Foo::new().add(p).build().unwrap())",
        &["Foo::new", "Foo::new().add", "build", "unwrap"],
    );
}

#[test]
fn reads_fallback_receiver_names_and_inner_calls() {
    for (source, expected) in [
        ("m!(f().m())", &["f", "m"][..]),
        ("m!(x[0].m())", &["m"]),
        ("m!((a).m())", &["m"]),
        ("m!(x?.m())", &["m"]),
        ("m!(x.await.m())", &["m"]),
        ("m!(A::B.m())", &["m"]),
        ("m!(f(g(h())))", &["f", "g", "h"]),
    ] {
        assert_names(source, expected);
    }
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
fn reads_ripgrep_invocations_and_transcribers() {
    assert_names("assert!(!set.is_match(\"foo.rs\"));", &["set.is_match"]);
    assert_names(
        "assert!(!set.matches_all_candidate(&crate::Candidate::new(path)));",
        &["set.matches_all_candidate", "crate::Candidate::new"],
    );
    assert_names(
        "macro_rules! test { ($path:expr, $options:expr) => { let set = GlobSetBuilder::new().add(pat).build().unwrap(); assert!(set.is_match($path)); if let Some(casei) = $options.casei { builder.case_insensitive(casei); } }; }",
        &["GlobSetBuilder::new", "GlobSetBuilder::new().add", "build", "unwrap", "set.is_match", "builder.case_insensitive"],
    );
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

#[test]
fn reads_fn_names_by_path() {
    for (source, expected) in [
        ("m!(Fn(u8); FnMut(u8); FnOnce(u8));", &[][..]),
        ("m!(custom::Fn())", &["custom::Fn"]),
        ("m!(let x: Fn(u8) = h();)", &["h"]),
        ("m!(S { x: Fn(u8), y: h() })", &["h"]),
        ("m!(&Fn(u8); h())", &["h"]),
        ("m!(a < b, Fn(x), h())", &["h"]),
        ("m!(fn g<T: Fn(u8) + Send + FnMut()>(t: T) { h() })", &["h"]),
        ("m!(let b: Box<dyn for<'a> Fn(&'a u8)> = h();)", &["h"]),
        (
            "m!(fn g<F>(f: F) where F: for<'a> Fn(&'a u8) { h() })",
            &["h"],
        ),
        ("m!(fn g(f: impl for<'a> Fn(&'a u8)) { h() })", &["h"]),
        (
            "m!(fn g<F>(f: F) where F: Fn(u8) -> (u8, u8) + FnOnce() { h() })",
            &["h"],
        ),
        (
            "m!(fn g<F>(f: F) where F: Fn() -> [u8; 2] + FnOnce() { h() })",
            &["h"],
        ),
        (
            "m!(fn g<F>(f: F) where F: Fn() -> &u8 + FnOnce() { h() })",
            &["h"],
        ),
        (
            "m!(fn g<F>(f: F) where F: Fn() -> ! + FnOnce() { h() })",
            &["h"],
        ),
        ("m!(std::ops::Fn(u8); h())", &["h"]),
        ("m!(core::ops::FnMut(); h())", &["h"]),
        ("m!(::std::ops::FnOnce(); h())", &["h"]),
        ("m!(::core::ops::Fn(u8); h())", &["h"]),
        ("m!(S { f: custom::Fn(1) })", &["custom::Fn"]),
        ("m!(x + custom::Fn(1))", &["custom::Fn"]),
        ("m!(&custom::Fn(1))", &["custom::Fn"]),
        ("m!(fn g<T: Fn(u8)>(t: T) { h() })", &["h"]),
        ("m!(fn g<T>(t: T) where T: Clone + Fn(u8) { h() })", &["h"]),
        ("m!(let b: Box<dyn A + Fn(u8)> = k();)", &["k"]),
        ("m!(let r: &dyn Fn(u8) = &k;)", &[]),
        (
            "m!(fn g<F>(f: F) where for<'a> F: Fn(&'a u8) { h() })",
            &["h"],
        ),
        ("m!(trait Tr: Fn(u8) { fn m(&self) { h() } })", &["h"]),
        ("m!(S { a: x < y, f: custom::Fn(1) })", &["custom::Fn"]),
        ("m!(fn f(x: impl Iterator<Item: Fn(u8)>) { h() })", &["h"]),
        (
            "m!(fn g<F>(f: F) where F: Fn(u8) + FnOnce(u8) { h() })",
            &["h"],
        ),
        ("m!(x + f(a) + custom::Fn(1))", &["f", "custom::Fn"]),
    ] {
        assert_names(source, expected);
    }
}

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
fn skips_qualified_match_arm_pattern() {
    assert_names("m!(match v { Self::V(x) => f(x), _ => g() })", &["f", "g"]);
}

#[test]
fn reads_match_arm_guard() {
    assert_names(
        "m!(match o { Some(x) if c(x) => h(), None => i() })",
        &["c", "h", "i"],
    );
}

#[test]
fn skips_nested_tuple_match_arm_pattern() {
    assert_names(
        "m!(match p { (Some(a), _) => j(a), _ => k() })",
        &["j", "k"],
    );
}

#[test]
fn skips_alternative_match_arm_patterns() {
    assert_names("m!(match v { A(x) | B(x) => f(x), _ => {} })", &["f"]);
}

#[test]
fn skips_qualified_if_let_pattern() {
    assert_names("m!(if let Self::V(x) = e() { l(x) })", &["e", "l"]);
}

#[test]
fn skips_qualified_let_pattern() {
    assert_names("m!(let Foo::Bar(a) = b();)", &["b"]);
}

#[test]
fn reads_call_before_standalone_pipe() {
    assert_names("m!(a(x) | b)", &["a"]);
}

#[test]
fn reads_call_before_equality_comparison() {
    assert_names("m!(Foo::new(1) == x)", &["Foo::new"]);
}

#[test]
fn reads_constructor_in_expression_position() {
    assert_names("m!(Some(1))", &["Some"]);
}

#[test]
fn reads_calls_before_assignment_and_pipe() {
    assert_names("m!(Some(g()) = o)", &["Some", "g"]);
    assert_names("m!(A(g()) | B)", &["A", "g"]);
}

#[test]
fn reads_comma_separated_arguments_without_match_arm() {
    assert_names("m!(f(a), g(b))", &["f", "g"]);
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
fn matches_definition_in_comment_does_not_shadow_std_macro() {
    assert_names(
        "// macro_rules! matches {}\nmatches!(f(), Some(g()))",
        &["f"],
    );
}

#[test]
fn matches_definition_in_string_does_not_shadow_std_macro() {
    assert_names(
        "m!(\"macro_rules! matches {}\"); matches!(f(), Some(g()))",
        &["f"],
    );
}

#[test]
fn reads_const_block_inside_turbofish() {
    assert_names("m!(f::<{ g() }>())", &["f", "g"]);
}

#[test]
fn reads_qualified_fn_call() {
    assert_names("m!(custom::Fn())", &["custom::Fn"]);
}

#[test]
fn skips_fn_trait_in_dyn_generic_type() {
    assert_names("m!(Box::new(x) as Box<dyn Fn(u8)>)", &["Box::new"]);
}

#[test]
fn skips_fnmut_trait_in_dyn_reference_type() {
    assert_names("m!(where_(f) as &dyn FnMut(u8))", &["where_"]);
}

#[test]
fn r2_rework_unit_block_arm_without_comma() {
    assert_names("m!(match v { A => {} B(x) => f(x) })", &["f"]);
}

#[test]
fn r2_rework_unit_block_arm_with_call_without_comma() {
    assert_names(
        "m!(match o { Some(x) => { a() } Other(y) => b() })",
        &["a", "b"],
    );
}

#[test]
fn r2_rework_unit_comma_separated_calls_unchanged() {
    assert_names("m!(f(a), g(b))", &["f", "g"]);
}

#[test]
fn r2_rework_unit_block_without_arrow_unchanged() {
    assert_names("m!({ g() } h())", &["g", "h"]);
}

#[test]
fn r2_rework_unit_matches_comparison_scrutinee() {
    assert_names("m!(matches!(a < b, Some(_)))", &[]);
}

#[test]
fn r2_rework_unit_matches_cast_scrutinee() {
    assert_names("m!(matches!(x as Vec<u8>, _))", &[]);
}

#[test]
fn r2_rework_unit_matches_shift_scrutinee() {
    assert_names("m!(matches!(a << g(), Some(_)))", &["g"]);
}

#[test]
fn macro_fn_trait_in_cast_type_is_not_a_call() {
    assert_names("m!(Box::new(x) as Box<dyn Fn(u8)>)", &["Box::new"]);
}

macro_rules! matches_compare_case {
    ($name:ident, $source:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_names($source, $expected);
        }
    };
}

matches_compare_case!(
    contract_generic_compare_matches_sum_after_cast,
    "m!(matches!(i as usize + n < len, Some(_)))",
    &[]
);
matches_compare_case!(
    contract_generic_compare_matches_reference_after_cast,
    "m!(matches!(n as usize + &a < g(), Some(_)))",
    &["g"]
);
matches_compare_case!(
    contract_generic_compare_matches_closure_annotation,
    "m!(matches!(|a: HashMap<K, V>| f(a), _))",
    &["f"]
);
matches_compare_case!(
    contract_generic_compare_matches_struct_field_comparison,
    "m!(matches!(S { x: a < g() }, Some(_)))",
    &["g"]
);

#[test]
fn macro_matches_sum_comparison_skips_pattern() {
    assert_names("m!(matches!(a + b < c, Some(_)))", &[]);
}

#[test]
fn macro_matches_reference_comparison_skips_pattern() {
    assert_names("m!(matches!(&a < &b, Some(_)))", &[]);
}

#[test]
fn macro_matches_associated_constant_comparison_skips_pattern() {
    assert_names("m!(matches!(Self::MAX < x, Some(_)))", &[]);
}

#[test]
fn macro_matches_turbofish_reads_scrutinee_not_pattern() {
    assert_names("m!(matches!(f::<A, B>(), Some(_)))", &["f"]);
}

#[test]
fn macro_arm_after_if_else_block_skips_pattern() {
    assert_names(
        "m!(match v { A => if c { 1 } else { 2 } B(x) => f(x) })",
        &["f"],
    );
}

#[test]
fn macro_arm_after_nested_match_block_skips_pattern() {
    assert_names(
        "m!(match v { A => match w { _ => 0 } B(x) => f(x) })",
        &["f"],
    );
}

#[test]
fn macro_arm_after_block_skips_path_keyword_and_binding_patterns() {
    for pattern in [
        "Self::V(x)",
        "super::V(x)",
        "crate::V(x)",
        "$crate::V(x)",
        "ref x",
        "mut x",
    ] {
        let source = format!("m!(match v {{ A => {{}} {pattern} => f(x) }})");
        assert_names(&source, &["f"]);
    }
}

#[test]
fn macro_arm_if_else_body_reads_all_calls() {
    assert_names(
        "m!(match v { A => if c() { g() } else { h() }, _ => k() })",
        &["c", "g", "h", "k"],
    );
}

#[test]
fn ignores_qualified_path_calls() {
    assert_names("m!(<T as Tr>::f())", &[]);
}
