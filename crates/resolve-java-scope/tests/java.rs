//! Exact-name matching: the Java bare-call method scope filter.

use ::resolve_context_memory::MemoryContext;
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, Node, NodeKind};
use resolve_java_scope::java_exact_name_filter;
use resolve_base_model::context::ResolutionContext;
use resolve_name_memo::ExactNameMemo;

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
    let candidates = ctx.shared_nodes_by_name(&r.reference_name);
    let memo = ExactNameMemo::default();
    let admits = java_exact_name_filter(&r, ctx, &memo).expect("bare Java call");
    let mut kept = candidates.iter().filter(|node| admits(node));
    let first = kept.next().map(|node| node.id.clone());
    assert!(kept.next().is_none(), "a namesake escaped the scope filter");
    first
}

fn project(source: &str, nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = context_of(nodes);
    ctx.add_file("FooTest.java", source);
    ctx
}

#[test]
fn unrelated_fail_method_is_not_a_java_bare_call_target() {
    let ctx = project(
        "class FooTest {\n\n\n\n  void test() { fail(); }\n}\n",
        vec![class("FooTest", "FooTest.java", 1), method("MethodSpecTest", "fail")],
    );
    assert_eq!(target(&ctx, "fail", EdgeKind::Calls, Language::Java), None);
}

#[test]
fn wildcard_static_import_keeps_its_owner_and_rejects_another() {
    let source = "import static org.junit.Assert.*;\nclass FooTest {\n\n\n  void test() { fail(); }\n}\n";
    let own = project(source, vec![class("FooTest", "FooTest.java", 2), method("Assert", "fail")]);
    assert_eq!(target(&own, "fail", EdgeKind::Calls, Language::Java), Some("Assert::fail".into()));
    let other = project(source, vec![class("FooTest", "FooTest.java", 2), method("Other", "fail")]);
    assert_eq!(target(&other, "fail", EdgeKind::Calls, Language::Java), None);
}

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
