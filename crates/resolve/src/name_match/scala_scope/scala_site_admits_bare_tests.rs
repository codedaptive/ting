// codechi:test rit
//! Fork `name-matcher.ts:7701-7727`: which members a Scala name written without a receiver can mean at its site.

use crate::name_match::ExactNameMemo;
use super::scala_site::ScalaSite;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// A context holding `main.scala` with `source`, a class `B` over lines 2-12 of it, and `extra` files and nodes.
fn context(source: &str, extra: &[(&str, &str)], nodes: Vec<Node>) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", source);
    for (path, text) in extra {
        ctx.add_file(path, text);
    }
    ctx.add_node(node("b", NodeKind::Class, "B", "B", "main.scala", Language::Scala, 2));
    for n in nodes {
        ctx.add_node(n);
    }
    ctx
}

fn admits_bare(ctx: &MemoryContext, line: u32, n: &Node) -> bool {
    let r = uref("caller", &n.name, EdgeKind::Calls.into(), "main.scala", Language::Scala, line);
    ScalaSite::new(&r, ctx, &ExactNameMemo::default()).admits_bare(n)
}

fn member(kind: NodeKind, qualified: &str, file: &str) -> Node {
    let name = qualified.rsplit("::").next().unwrap_or(qualified);
    node("m", kind, name, qualified, file, Language::Scala, 2)
}

#[test]
fn a_member_of_an_unrelated_type_is_dropped_inside_a_class() {
    let ctx = context("\nclass B {\n  def run() = bar()\n}\n", &[], vec![]);
    assert!(!admits_bare(&ctx, 3, &member(NodeKind::Method, "Utils::bar", "utils.scala")));
}

#[test]
fn a_member_imported_by_name_or_through_braces_is_kept() {
    let ctx = context("import a.Utils.{bar, baz}\nclass B {\n  def run() = bar()\n}\n", &[], vec![]);
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Method, "Utils::bar", "utils.scala")));
    assert!(!admits_bare(&ctx, 3, &member(NodeKind::Method, "Other::bar", "other.scala")));
}

#[test]
fn an_import_through_a_value_keeps_every_member() {
    let ctx = context("import builder._\nclass B {\n  def run() = bar()\n}\n", &[], vec![]);
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Method, "Other::bar", "other.scala")));
}

#[test]
fn a_supertype_of_an_imported_object_is_in_scope() {
    let dsl = node("dsl", NodeKind::Module, "Dsl", "Dsl", "dsl.scala", Language::Scala, 1);
    let ctx = context("import x.Dsl._\nclass B {\n  def run() = bar()\n}\n", &[("dsl.scala", "object Dsl extends Api\n")], vec![dsl]);
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Method, "Api::bar", "api.scala")));
}

#[test]
fn a_package_objects_supertype_is_in_scope_in_its_package() {
    let files = [("client4/package.scala", "package object client4 extends SttpApi\n")];
    let ctx = context("package sttp.client4\nclass B {\n  def run() = multipart()\n}\n", &files, vec![]);
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Method, "SttpApi::multipart", "api.scala")));
}

#[test]
fn a_supertype_of_the_enclosing_class_is_in_scope() {
    let ctx = context("\nclass B extends A {\n  def run() = helper()\n}\n", &[], vec![]);
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Method, "A::helper", "a.scala")));
}

#[test]
fn at_top_level_every_member_is_kept() {
    let ctx = context("\n\n\n\n\n\n\n\n\n\n\n\n\nbar()\n", &[], vec![]);
    assert!(admits_bare(&ctx, 14, &member(NodeKind::Method, "Utils::bar", "utils.scala")));
}

#[test]
fn a_same_file_unowned_or_non_member_candidate_is_kept() {
    let ctx = context("\nclass B {\n  def run() = bar()\n}\n", &[], vec![]);
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Method, "Utils::bar", "main.scala")));
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Method, "bar", "utils.scala")));
    assert!(admits_bare(&ctx, 3, &member(NodeKind::Class, "Utils::bar", "utils.scala")));
}

#[test]
fn a_locally_bound_name_keeps_only_candidates_inside_its_binder() {
    let mut run = node("run", NodeKind::Method, "run", "B::run", "main.scala", Language::Scala, 3);
    run.end_line = 5;
    let ctx = context("\nclass B {\n  def run(f: Int => Int) = {\n    f(1)\n  }\n}\n", &[], vec![run]);
    let mut inner = member(NodeKind::Variable, "B::run::f", "main.scala");
    (inner.start_line, inner.end_line) = (3, 3);
    assert!(admits_bare(&ctx, 4, &inner));
    assert!(!admits_bare(&ctx, 4, &member(NodeKind::Field, "B::f", "main.scala")));
    assert!(!admits_bare(&ctx, 4, &member(NodeKind::Function, "f", "f.scala")));
}
