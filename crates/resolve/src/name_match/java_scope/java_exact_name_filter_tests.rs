// codechi:test rit
//! The Java bare-call method scope filter on its own (fork `name-matcher.ts:14550,14591,5000-5019`).

use crate::name_match::ExactNameMemo;
use super::java_exact_name_filter::java_exact_name_filter;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn class(name: &str, file: &str, line: u32) -> Node {
    node(name, NodeKind::Class, name, name, file, Language::Java, line)
}

fn method(qualified_name: &str) -> Node {
    node(qualified_name, NodeKind::Method, "helper", qualified_name, "Elsewhere.java", Language::Java, 1)
}

fn project(source: &str, nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = context_of(nodes);
    ctx.add_file("C.java", source);
    ctx
}

fn call(name: &str) -> ::resolve_base::types::UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), "C.java", Language::Java, 3)
}

/// Whether the filter keeps each candidate; panics when it does not apply.
fn keeps(ctx: &MemoryContext, name: &str, candidates: &[Node]) -> Vec<bool> {
    let r = call(name);
    let memo = ExactNameMemo::default();
    let admits = java_exact_name_filter(&r, ctx, &memo).unwrap_or_else(|| panic!("no Java filter for {name}"));
    candidates.iter().map(|n| admits(n)).collect()
}

#[test]
fn a_bare_java_call_gets_a_filter_and_other_references_do_not() {
    let ctx = project("", vec![]);
    for name in ["helper", "_x", "$y", "a1$"] {
        assert!(java_exact_name_filter(&call(name), &ctx, &ExactNameMemo::default()).is_some(), "{name}");
    }
    for name in ["a.b", "1x", "", "é"] {
        assert!(java_exact_name_filter(&call(name), &ctx, &ExactNameMemo::default()).is_none(), "{name}");
    }
    let reference = uref("caller", "helper", EdgeKind::References.into(), "C.java", Language::Java, 3);
    assert!(java_exact_name_filter(&reference, &ctx, &ExactNameMemo::default()).is_none());
    let kotlin = uref("caller", "helper", EdgeKind::Calls.into(), "C.kt", Language::Kotlin, 3);
    assert!(java_exact_name_filter(&kotlin, &ctx, &ExactNameMemo::default()).is_none());
    let instantiates = uref("caller", "Helper", ReferenceKind::Edge(EdgeKind::Instantiates), "C.java", Language::Java, 3);
    assert!(java_exact_name_filter(&instantiates, &ctx, &ExactNameMemo::default()).is_none());
}

/// The owner is the segment before the last `::`, so a nested type's method is owned by the nested type.
#[test]
fn the_owner_is_the_last_segment_before_the_name() {
    let ctx = project("class Inner {\n\n  void t() { helper(); }\n}\n", vec![class("Inner", "C.java", 1)]);
    let candidates = [method("pkg::Outer::Inner::helper"), method("pkg::Inner::Outer::helper"), method("Inner::helper")];
    assert_eq!(keeps(&ctx, "helper", &candidates), [true, false, true]);
}

#[test]
fn ownerless_methods_and_non_methods_are_kept() {
    let ctx = project("class C {\n\n  void t() { helper(); }\n}\n", vec![class("C", "C.java", 1)]);
    let field = node("f", NodeKind::Field, "helper", "Other::helper", "O.java", Language::Java, 1);
    let function = node("g", NodeKind::Function, "helper", "Other::helper", "O.java", Language::Java, 1);
    assert_eq!(keeps(&ctx, "helper", &[method("helper"), field, function, method("Other::helper")]), [true, true, true, false]);
}

/// The walk goes two supertypes up: `C extends A`, `A extends Base`, so `Base`'s method is in scope and a third
/// class's is not.
#[test]
fn a_supertype_of_a_supertype_is_in_scope() {
    let mut ctx = project("class C extends A {\n\n  void t() { helper(); }\n}\n", vec![class("C", "C.java", 1), class("A", "A.java", 1)]);
    ctx.add_file("A.java", "abstract class A extends Base {\n}\n");
    assert_eq!(keeps(&ctx, "helper", &[method("pkg::Base::helper"), method("pkg::Other::helper")]), [true, false]);
}

#[test]
fn a_static_import_puts_its_owner_in_scope_without_a_hierarchy() {
    let source = "import static a.Wild.*;\nimport static a.Single.helper;\nimport static a.Wrong.other;\n";
    let ctx = project(source, vec![]);
    let candidates = [method("Wild::helper"), method("Single::helper"), method("Wrong::helper")];
    assert_eq!(keeps(&ctx, "helper", &candidates), [true, true, false]);
}

/// Only a type declaration around the call starts the walk (5006-5008); a method around it does not.
#[test]
fn only_type_kinds_around_the_call_start_the_walk() {
    let enclosing_method = node("m", NodeKind::Method, "Around", "C::Around", "C.java", Language::Java, 2);
    let ctx = project("class C {\n  void Around() {\n helper();\n }\n}\n", vec![class("C", "C.java", 1), enclosing_method]);
    assert_eq!(keeps(&ctx, "helper", &[method("C::helper"), method("Around::helper")]), [true, false]);
}

#[test]
fn a_type_ending_on_the_calls_line_holds_it_and_one_ending_before_does_not() {
    let mut ends_here = class("Here", "C.java", 1);
    ends_here.end_line = 3;
    let mut ends_before = class("Before", "C.java", 1);
    ends_before.end_line = 2;
    let ctx = project("class Here {\n\n helper(); }\n", vec![ends_here, ends_before]);
    assert_eq!(keeps(&ctx, "helper", &[method("Here::helper"), method("Before::helper")]), [true, false]);
}
