// codechi:test rit
//! Fork `name-matcher.ts:5089-5103`: `Owner.name` at the method's column, after `const` / `factory` / `external`.

use crate::name_match::ExactNameMemo;
use super::is_dart_constructor::is_dart_constructor;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(name: &str, qualified: &str, line: u32, column: u32) -> Node {
    let mut n = node("m", NodeKind::Method, name, qualified, "provider.dart", Language::Dart, line);
    n.start_column = column;
    n
}

fn constructor(source: &str, n: &Node) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("provider.dart", source);
    is_dart_constructor(n, &ctx, &ExactNameMemo::default())
}

#[test]
fn a_const_named_constructor_is_one() {
    let src = "class BlocProvider {\n  const BlocProvider.value(x);\n}\n";
    assert!(constructor(src, &method("value", "BlocProvider::value", 2, 2)));
}

#[test]
fn factory_and_plain_named_constructors_are_ones() {
    assert!(constructor("class A {\n  factory A.of(x) => A();\n}\n", &method("of", "A::of", 2, 2)));
    assert!(constructor("class A {\n  A . named();\n}\n", &method("named", "A::named", 2, 2)));
    assert!(constructor("class A {\n  const factory A.x() = _X;\n}\n", &method("x", "A::x", 2, 2)));
}

#[test]
fn each_modifier_alone_or_in_a_run_comes_before_the_owner() {
    assert!(constructor("class A {\n  const A.x();\n}\n", &method("x", "A::x", 2, 2)));
    assert!(constructor("class A {\n  factory A.x() => A();\n}\n", &method("x", "A::x", 2, 2)));
    assert!(constructor("class A {\n  external A.x();\n}\n", &method("x", "A::x", 2, 2)));
    assert!(constructor("class A {\n  external  const\tA.x();\n}\n", &method("x", "A::x", 2, 2)));
}

#[test]
fn a_modifier_needs_whitespace_after_it_and_no_other_word_is_one() {
    assert!(!constructor("class A {\n  constA.x();\n}\n", &method("x", "A::x", 2, 2)));
    assert!(!constructor("class A {\n  static A.x();\n}\n", &method("x", "A::x", 2, 2)));
}

#[test]
fn a_dollar_underscore_or_digit_after_the_name_lengthens_it() {
    assert!(!constructor("class A {\n  A.x$();\n}\n", &method("x", "A::x", 2, 2)));
    assert!(!constructor("class A {\n  A.x_();\n}\n", &method("x", "A::x", 2, 2)));
    assert!(!constructor("class A {\n  A.x2();\n}\n", &method("x", "A::x", 2, 2)));
}

#[test]
fn the_name_may_end_the_line_or_meet_any_other_character() {
    assert!(constructor("class A {\n  A.x\n}\n", &method("x", "A::x", 2, 2)));
    assert!(constructor("class A {\n  A.x ();\n}\n", &method("x", "A::x", 2, 2)));
    assert!(constructor("class A {\n  A.xé();\n}\n", &method("x", "A::x", 2, 2)));
}

#[test]
fn a_method_returning_the_owner_is_not() {
    assert!(!constructor("class A {\n  A value() => this;\n}\n", &method("value", "A::value", 2, 2)));
}

#[test]
fn a_longer_name_after_the_dot_is_not() {
    assert!(!constructor("class A {\n  A.values();\n}\n", &method("value", "A::value", 2, 2)));
}

#[test]
fn the_head_is_read_from_the_column() {
    assert!(!constructor("class A {\n  x; A.value();\n}\n", &method("value", "A::value", 2, 2)));
}

#[test]
fn an_unowned_method_a_function_or_another_language_is_not() {
    let src = "class A {\n  A.value();\n}\n";
    assert!(!constructor(src, &method("value", "value", 2, 2)));
    let mut function = method("value", "A::value", 2, 2);
    function.kind = NodeKind::Function;
    assert!(!constructor(src, &function));
    let mut kotlin = method("value", "A::value", 2, 2);
    kotlin.language = Language::Kotlin;
    assert!(!constructor(src, &kotlin));
}
