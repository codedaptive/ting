// codechi:test rit
//! Fork `name-matcher.ts:7714-7727`: the enclosing types, anonymous bases and their supertypes, at most 60.

use super::scala_enclosing_types::scala_enclosing_types;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn set(items: &[&str]) -> std::collections::HashSet<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn site(line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref("caller", "helper", EdgeKind::Calls.into(), "main.scala", Language::Scala, line)
}

#[test]
fn the_enclosing_class_and_its_supertypes_transitively() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", "class B extends A with T {\n  def run() = helper()\n}\n");
    ctx.add_file("a.scala", "abstract class A extends Root\n");
    ctx.add_node(node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 1));
    ctx.add_node(node("a", NodeKind::Class, "A", "A", "a.scala", Language::Scala, 1));
    assert_eq!(scala_enclosing_types(&site(2), &ctx), Some(set(&["B", "A", "T", "Root"])));
}

#[test]
fn an_anonymous_class_base_counts() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", "object Main {\n  new OptionParser[C](\"x\") {\n    helper()\n");
    ctx.add_node(node("m", NodeKind::Module, "Main", "Main", "main.scala", Language::Scala, 1));
    assert_eq!(scala_enclosing_types(&site(3), &ctx), Some(set(&["Main", "OptionParser"])));
}

#[test]
fn a_top_level_site_has_no_enclosing_types() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", "\n\n\n\n\n\n\n\n\n\n\n\nhelper()\n");
    ctx.add_node(node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 1));
    ctx.add_node(node("f", NodeKind::Method, "run", "run", "main.scala", Language::Scala, 10));
    assert_eq!(scala_enclosing_types(&site(13), &ctx), None);
}

#[test]
fn the_walk_visits_at_most_60_types() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", "class T0 extends T1 {\n  helper()\n}\n");
    ctx.add_node(node("t0", NodeKind::Class, "T0", "T0", "main.scala", Language::Scala, 1));
    for i in 1..100 {
        let file = format!("t{i}.scala");
        ctx.add_file(&file, &format!("trait T{i} extends T{}\n", i + 1));
        ctx.add_node(node(&format!("t{i}"), NodeKind::Trait, &format!("T{i}"), &format!("T{i}"), &file, Language::Scala, 1));
    }
    let found = scala_enclosing_types(&site(2), &ctx).unwrap_or_default();
    assert_eq!(found.len(), 60);
    assert!(found.contains("T59") && !found.contains("T60"));
}
