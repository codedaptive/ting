// codechi:test rit
//! Fork `name-matcher.ts:7880-7898`: supertypes of imported objects and of the file's package objects.

use crate::name_match::ExactNameMemo;
use super::scala_imported_supertypes::scala_imported_supertypes;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn set(items: &[&str]) -> std::collections::HashSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn an_imported_object_brings_its_supertypes_transitively() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("dsl.scala", "object Dsl extends Api\n");
    ctx.add_file("api.scala", "trait Api extends Base\n");
    ctx.add_node(node("dsl", NodeKind::Module, "Dsl", "Dsl", "dsl.scala", Language::Scala, 1));
    ctx.add_node(node("api", NodeKind::Trait, "Api", "Api", "api.scala", Language::Scala, 1));
    let found = scala_imported_supertypes("import x.Dsl._\n", &["Dsl".to_owned()], &ctx, &ExactNameMemo::default());
    assert_eq!(found, set(&["Api", "Base"]));
}

#[test]
fn a_package_clause_brings_its_package_objects_supertypes() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("client4/package.scala", "package sttp\npackage object client4 extends SttpApi\n");
    let found = scala_imported_supertypes("package sttp.client4\n", &[], &ctx, &ExactNameMemo::default());
    assert_eq!(found, set(&["SttpApi"]));
}

#[test]
fn nothing_imported_and_no_package_has_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("client4/package.scala", "package object client4 extends SttpApi\n");
    assert!(scala_imported_supertypes("object Main\n", &[], &ctx, &ExactNameMemo::default()).is_empty());
}

#[test]
fn the_walk_stops_at_its_cap() {
    let mut ctx = MemoryContext::default();
    let source: String = (0..200).map(|i| format!("package object p{i} extends p{}\n", i + 1)).collect();
    ctx.add_file("chain.scala", &source);
    let found = scala_imported_supertypes("package p0\n", &[], &ctx, &ExactNameMemo::default());
    assert_eq!(found.len(), 120);
    assert!(found.contains("p120") && !found.contains("p121"));
}
