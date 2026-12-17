// codechi:test rit
//! Fork `name-matcher.ts:7862-7877`: each `package object`'s supertypes, read from the Scala sources.

use crate::name_match::ExactNameMemo;
use super::scala_package_objects::scala_package_objects;
use ::resolve_base::context::MemoryContext;

#[test]
fn reads_the_supertypes_of_each_package_object() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("client4/package.scala", "package sttp\n\npackage object client4 extends sttp.SttpApi with Other[F] {\n}\n");
    let objects = scala_package_objects(&ctx, &ExactNameMemo::default());
    assert_eq!(objects.get("client4"), Some(&vec!["SttpApi".to_owned(), "Other".to_owned()]));
}

#[test]
fn drops_constructor_arguments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("p.scala", "package object p extends Base(1) with T\n");
    let objects = scala_package_objects(&ctx, &ExactNameMemo::default());
    assert_eq!(objects.get("p"), Some(&vec!["Base".to_owned(), "T".to_owned()]));
}

#[test]
fn collects_a_name_declared_in_two_files() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.scala", "package object p extends A\n");
    ctx.add_file("b.scala", "package object p extends B\n");
    let mut supers = scala_package_objects(&ctx, &ExactNameMemo::default()).remove("p").unwrap_or_default();
    supers.sort();
    assert_eq!(supers, vec!["A", "B"]);
}

#[test]
fn skips_other_languages_and_objects_that_extend_nothing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.kt", "package object k extends A\n");
    ctx.add_file("b.scala", "package object q\n");
    assert!(scala_package_objects(&ctx, &ExactNameMemo::default()).is_empty());
}
