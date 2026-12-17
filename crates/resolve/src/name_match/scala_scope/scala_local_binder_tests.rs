// codechi:test rit
//! Fork `name-matcher.ts:7792-7824`: the function or open block that binds a name around a Scala site.

use super::scala_local_binder::scala_local_binder;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn span(kind: NodeKind, id: &str, start: u32, end: u32) -> Node {
    let mut n = node(id, kind, id, id, "main.scala", Language::Scala, start);
    n.end_line = end;
    n
}

/// The id of the binder of `name` at `line`.
fn binder(source: &str, nodes: Vec<Node>, name: &str, line: u32) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", source);
    for n in nodes {
        ctx.add_node(n);
    }
    let r = uref("caller", name, EdgeKind::Calls.into(), "main.scala", Language::Scala, line);
    scala_local_binder(name, &r, &ctx).map(|n| n.id)
}

mod integration {
    use super::*;

    #[test]
    fn zit_regex_once_u2_binder_names_boundaries_and_escaping() {
        let src = "def run() = {\n  val fooBar = 0; val foo = 1; val a.b = 2\n  foo()\n";
        let fun = || vec![span(NodeKind::Function, "run", 1, 3)];
        assert_eq!(binder(src, fun(), "foo", 3), Some("run".into()));
        assert_eq!(binder("def run() = {\n  val fooBar = 0\n  foo()\n", fun(), "foo", 3), None);
        assert_eq!(binder(src, fun(), "missing", 3), None);
        assert_eq!(binder(src, fun(), "a.b", 3), Some("run".into()));
        assert_eq!(binder("def run() = { val axb = 1; a.b() }", fun(), "a.b", 1), None);
    }
}

#[test]
fn a_parameter_binds_in_its_function() {
    let src = "def run(f: Boolean => Int) = {\n  f(true)\n}\n";
    assert_eq!(binder(src, vec![span(NodeKind::Function, "run", 1, 3)], "f", 2), Some("run".into()));
}

#[test]
fn an_implicit_parameter_after_a_comma_binds() {
    let src = "def run(x: Int, implicit f: Int => Int) =\n  f(x)\n";
    assert_eq!(binder(src, vec![span(NodeKind::Method, "run", 1, 2)], "f", 2), Some("run".into()));
}

#[test]
fn a_val_a_lambda_and_a_generator_bind() {
    let fun = || vec![span(NodeKind::Function, "run", 1, 3)];
    assert_eq!(binder("def run() = {\n  lazy val g = h\n  g()\n", fun(), "g", 3), Some("run".into()));
    assert_eq!(binder("def run() = {\n  xs.map { g => \n  g()\n", fun(), "g", 3), Some("run".into()));
    assert_eq!(binder("def run() = {\n  for (g <- gs)\n  g()\n", fun(), "g", 3), Some("run".into()));
    assert_eq!(binder("def run() = {\n  xs.map((g, h) =>\n  g()\n", fun(), "g", 3), Some("run".into()));
}

#[test]
fn a_member_access_is_no_lambda_binder() {
    assert_eq!(binder("def run() = {\n  a.g => 1\n  g()\n", vec![span(NodeKind::Function, "run", 1, 3)], "g", 3), None);
}

#[test]
fn the_innermost_function_is_the_binder() {
    let nodes = vec![span(NodeKind::Function, "outer", 1, 5), span(NodeKind::Method, "inner", 2, 4)];
    let src = "def outer() = {\n  def inner(f: Int) = {\n    f(1)\n  }\n}\n";
    assert_eq!(binder(src, nodes, "f", 3), Some("inner".into()));
}

#[test]
fn an_unbound_name_has_no_binder() {
    assert_eq!(binder("def run() = {\n  f(true)\n}\n", vec![span(NodeKind::Function, "run", 1, 3)], "f", 2), None);
}

#[test]
fn in_a_class_body_a_binder_in_an_open_block_binds() {
    let src = "class S extends Suite {\n  test(\"x\") {\n    forAll { (e: E, f: A => B) =>\n      f(1)\n";
    assert_eq!(binder(src, vec![span(NodeKind::Class, "S", 1, 9)], "f", 4), Some("S".into()));
}

#[test]
fn in_a_class_body_a_closed_sibling_block_does_not_bind() {
    let src = "class S extends Suite {\n  test(\"a\") { val f = 1 }\n  test(\"b\") {\n    f(1)\n";
    assert_eq!(binder(src, vec![span(NodeKind::Class, "S", 1, 9)], "f", 4), None);
}

#[test]
fn in_a_class_body_a_member_at_the_body_depth_does_not_bind() {
    let src = "class S {\n  val f = 1\n  test(\"b\") {\n    f(1)\n";
    assert_eq!(binder(src, vec![span(NodeKind::Class, "S", 1, 9)], "f", 4), None);
}

#[test]
fn no_scope_around_the_site_has_no_binder() {
    assert_eq!(binder("val f = 1\nf(1)\n", vec![], "f", 2), None);
}

#[test]
fn a_val_binds_up_to_a_non_ascii_letter_as_the_forks_ascii_word_boundary_reads_it() {
    let src = "def run() = {\n  val gé = h\n  g()\n";
    assert_eq!(binder(src, vec![span(NodeKind::Function, "run", 1, 3)], "g", 3), Some("run".into()));
}
