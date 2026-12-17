// codechi:test rit
//! Fork `name-matcher.ts:6157-6172`: the supertypes of every Dart type declaration of a name.

use super::dart_supertypes_of::dart_supertypes_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn collects_the_supertypes_of_each_dart_declaration() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.dart", "class A extends B {}\n");
    ctx.add_file("a2.dart", "class A implements C {}\n");
    ctx.add_node(node("a", NodeKind::Class, "A", "A", "a.dart", Language::Dart, 1));
    ctx.add_node(node("a2", NodeKind::Class, "A", "A", "a2.dart", Language::Dart, 1));
    assert_eq!(dart_supertypes_of("A", &ctx), vec!["B", "C"]);
}

#[test]
fn skips_other_languages_and_non_types() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.kt", "class A extends B {}\n");
    ctx.add_file("m.dart", "A extends B() {}\n");
    ctx.add_node(node("a", NodeKind::Class, "A", "A", "a.kt", Language::Kotlin, 1));
    ctx.add_node(node("m", NodeKind::Method, "A", "X::A", "m.dart", Language::Dart, 1));
    assert!(dart_supertypes_of("A", &ctx).is_empty());
}
