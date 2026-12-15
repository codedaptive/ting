use super::assert_names;

#[test]
fn r2_rework_unit_block_arm_with_call_without_comma() {
    assert_names(
        "m!(match o { Some(x) => { a() } Other(y) => b() })",
        &["a", "b"],
    );
}

#[test]
fn r2_rework_unit_block_without_arrow_unchanged() {
    assert_names("m!({ g() } h())", &["g", "h"]);
}

#[test]
fn matches_reads_the_scrutinee_through_operators_and_generics() {
    assert_names("m!(matches!(a < b, Some(_)))", &[]);
    assert_names("m!(matches!(x as Vec<u8>, _))", &[]);
    assert_names("m!(matches!(a << g(), Some(_)))", &["g"]);
    assert_names("m!(matches!(a + b < c, Some(_)))", &[]);
    assert_names("m!(matches!(&a < &b, Some(_)))", &[]);
    assert_names("m!(matches!(Self::MAX < x, Some(_)))", &[]);
    assert_names("m!(matches!(f::<A, B>(), Some(_)))", &["f"]);
}

#[test]
fn patterns_after_block_arms_are_not_calls() {
    assert_names(
        "m!(match v { A => if c { 1 } else { 2 } B(x) => f(x) })",
        &["f"],
    );
    assert_names(
        "m!(match v { A => match w { _ => 0 } B(x) => f(x) })",
        &["f"],
    );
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
