// codechi:test rit
//! Exact-name matching: the Java bare-call method scope filter.

use crate::name_match::ExactNameMemo;
use super::match_by_exact_name;
use crate::rust::RustMemo;
use crate::driver::go::GoMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn class(name: &str, file: &str, line: u32) -> Node {
    node(name, NodeKind::Class, name, name, file, Language::Java, line)
}

fn method(owner: &str, name: &str) -> Node {
    node(
        &format!("{owner}::{name}"), NodeKind::Method, name,
        &format!("pkg::{owner}::{name}"), &format!("{owner}.java"), Language::Java, 2,
    )
}

fn target(ctx: &MemoryContext, name: &str, kind: EdgeKind, language: Language) -> Option<String> {
    let r = uref("caller", name, kind.into(), "FooTest.java", language, 5);
    match_by_exact_name(&r, ctx, &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default()).map(|m| m.target_node_id)
}

fn project(source: &str, nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = context_of(nodes);
    ctx.add_file("FooTest.java", source);
    ctx
}

/// Fork name-matcher.ts:14550,14591,5000-5018: an unrelated class's method is not in scope.
#[test]
fn unrelated_fail_method_is_not_a_java_bare_call_target() {
    let ctx = project(
        "class FooTest {\n\n\n\n  void test() { fail(); }\n}\n",
        vec![class("FooTest", "FooTest.java", 1), method("MethodSpecTest", "fail")],
    );
    assert_eq!(target(&ctx, "fail", EdgeKind::Calls, Language::Java), None);
}

/// Fork name-matcher.ts:5003-5005,5046-5060: a wildcard static import names the owner.
#[test]
fn wildcard_static_import_keeps_its_owner_and_rejects_another() {
    let source = "import static org.junit.Assert.*;\nclass FooTest {\n\n\n  void test() { fail(); }\n}\n";
    let own = project(source, vec![class("FooTest", "FooTest.java", 2), method("Assert", "fail")]);
    assert_eq!(target(&own, "fail", EdgeKind::Calls, Language::Java), Some("Assert::fail".into()));
    let other = project(source, vec![class("FooTest", "FooTest.java", 2), method("Other", "fail")]);
    assert_eq!(target(&other, "fail", EdgeKind::Calls, Language::Java), None);
}

/// Fork name-matcher.ts:5003-5005,5046-5060: a member static import names only that member.
#[test]
fn member_static_import_keeps_its_member_and_rejects_another() {
    let source = "import static org.junit.Assert.fail;\nclass FooTest {\n\n\n  void test() { fail(); }\n}\n";
    let own = project(source, vec![class("FooTest", "FooTest.java", 2), method("Assert", "fail")]);
    assert_eq!(target(&own, "fail", EdgeKind::Calls, Language::Java), Some("Assert::fail".into()));
    let other = project(source, vec![class("FooTest", "FooTest.java", 2), method("Other", "fail")]);
    assert_eq!(target(&other, "fail", EdgeKind::Calls, Language::Java), None);
    let wrong_member = project(source, vec![class("FooTest", "FooTest.java", 2), method("Assert", "helper")]);
    assert_eq!(target(&wrong_member, "helper", EdgeKind::Calls, Language::Java), None);
}

/// Fork name-matcher.ts:5010-5016,5031-5039: extends and implements remove generics and package prefixes.
#[test]
fn direct_supertype_and_interface_methods_are_in_scope() {
    let source = "class B extends pkg.A<String> implements pkg.I {\n\n\n\n  void test() { helper(); }\n}\n";
    for owner in ["A", "I"] {
        let ctx = project(source, vec![class("B", "FooTest.java", 1), method(owner, "helper")]);
        assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Java), Some(format!("{owner}::helper")));
    }
    let ctx = project(source, vec![class("B", "FooTest.java", 1), method("Other", "helper")]);
    assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Java), None);
}

/// Fork name-matcher.ts:5010-5016,5031-5039: supertype declarations are traversed breadth-first.
#[test]
fn second_level_supertype_method_is_in_scope() {
    let mut ctx = project(
        "class B extends A {\n\n\n\n  void test() { helper(); }\n}\n",
        vec![class("B", "FooTest.java", 1), class("A", "A.java", 1), method("Base", "helper")],
    );
    ctx.add_file("A.java", "class A extends Base {\n}\n");
    assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Java), Some("Base::helper".into()));
    ctx.add_node(method("Other", "helper"));
    assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Java), Some("Base::helper".into()));
}

/// Fork name-matcher.ts:4987,5006-5015: an enclosing Java type names its own methods.
#[test]
fn enclosing_type_method_is_in_scope() {
    let source = "class FooTest {\n\n\n\n  void test() { helper(); }\n}\n";
    let own = project(source, vec![class("FooTest", "FooTest.java", 1), method("FooTest", "helper")]);
    assert_eq!(target(&own, "helper", EdgeKind::Calls, Language::Java), Some("FooTest::helper".into()));
    let other = project(source, vec![class("FooTest", "FooTest.java", 1), method("Other", "helper")]);
    assert_eq!(target(&other, "helper", EdgeKind::Calls, Language::Java), None);
}

/// Fork name-matcher.ts:5001-5002: a method without an owner is kept.
#[test]
fn ownerless_method_is_kept() {
    let free = node("free", NodeKind::Method, "helper", "helper", "free.java", Language::Java, 1);
    let ctx = project("class FooTest {\n\n\n\n helper();\n}\n", vec![class("FooTest", "FooTest.java", 1), free]);
    assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Java), Some("free".into()));
}

/// Fork name-matcher.ts:14591: non-method candidates are not filtered.
#[test]
fn free_function_namesake_is_kept() {
    let free = node("free", NodeKind::Function, "helper", "helper", "free.java", Language::Java, 1);
    let ctx = project("class FooTest {\n\n\n\n helper();\n}\n", vec![class("FooTest", "FooTest.java", 1), free]);
    assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Java), Some("free".into()));
}

/// Fork name-matcher.ts:14550,14591: the Java filter does not apply to Kotlin calls.
#[test]
fn kotlin_bare_call_still_binds_a_method_namesake() {
    let candidate = node("kotlin", NodeKind::Method, "helper", "Other::helper", "Other.kt", Language::Kotlin, 1);
    let ctx = project("helper()", vec![candidate]);
    assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Kotlin), Some("kotlin".into()));
}

/// Fork name-matcher.ts:14550,14591: Java references are not bare calls.
#[test]
fn java_references_still_bind_a_method_namesake() {
    let ctx = project("class FooTest {\n\n\n\n helper;\n}\n", vec![class("FooTest", "FooTest.java", 1), method("Other", "helper")]);
    assert_eq!(target(&ctx, "helper", EdgeKind::References, Language::Java), Some("Other::helper".into()));
}

/// Fork name-matcher.ts:4987,5006-5008: a type outside the reference's lines is not enclosing.
#[test]
fn non_enclosing_type_does_not_put_its_method_in_scope() {
    let mut outside = class("Other", "FooTest.java", 8);
    outside.end_line = 10;
    let ctx = project("class FooTest {\n\n\n\n helper();\n}\n\nclass Other {}\n", vec![class("FooTest", "FooTest.java", 1), outside, method("Other", "helper")]);
    assert_eq!(target(&ctx, "helper", EdgeKind::Calls, Language::Java), None);
}
