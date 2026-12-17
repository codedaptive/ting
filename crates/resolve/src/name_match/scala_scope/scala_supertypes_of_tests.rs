// codechi:test rit
//! Fork `name-matcher.ts:7829-7857`: a Scala type's `extends` / `with` names, read from its declarations.

use super::scala_supertypes_of::scala_supertypes_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn supers(source: &str, kind: NodeKind, language: Language) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("b.scala", source);
    ctx.add_node(node("b", kind, "B", "B", "b.scala", language, 2));
    scala_supertypes_of("B", &ctx)
}

#[test]
fn reads_extends_and_with_dropping_arguments_and_paths() {
    let src = "// header\nclass B[T](x: Int) extends cats.A[T](x) with T2 with Serializable {\n  def f = 1\n}\n";
    assert_eq!(supers(src, NodeKind::Class, Language::Scala), vec!["A", "T2", "Serializable"]);
}

#[test]
fn reads_a_head_split_over_lines() {
    let src = "\nobject B\n  extends A\n  with T {\n";
    assert_eq!(supers(src, NodeKind::Module, Language::Scala), vec!["A", "T"]);
}

#[test]
fn drops_derives_and_stops_at_a_definition() {
    let src = "\nenum B extends A derives Eq = X\n";
    assert_eq!(supers(src, NodeKind::Enum, Language::Scala), vec!["A", "Eq"]);
}

#[test]
fn a_type_without_extends_has_none() {
    assert!(supers("\nclass B {\n", NodeKind::Class, Language::Scala).is_empty());
}

#[test]
fn a_method_or_another_language_is_not_read() {
    assert!(supers("\nclass B extends A {\n", NodeKind::Method, Language::Scala).is_empty());
    assert!(supers("\nclass B extends A {\n", NodeKind::Class, Language::Kotlin).is_empty());
}
