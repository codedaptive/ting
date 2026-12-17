// codechi:test rit
//! Fork `name-matcher.ts:7735-7751`: the `new T { … }` blocks still open at a Scala site.

use super::scala_anonymous_bases::scala_anonymous_bases;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn bases(source: &str, line: u32) -> Vec<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.scala", source);
    scala_anonymous_bases(&uref("caller", "head", EdgeKind::Calls.into(), "main.scala", Language::Scala, line), &ctx)
}

#[test]
fn an_open_new_block_names_its_type() {
    let src = "object Main {\n  val p = new scopt.OptionParser[Config](\"scopt\") {\n    head(\"scopt\")\n";
    assert_eq!(bases(src, 3), vec!["OptionParser"]);
}

#[test]
fn mixins_are_named_too() {
    let src = "val p = new A[Int](1) with B[X] with c.D {\n  head()\n";
    assert_eq!(bases(src, 2), vec!["A", "B", "D"]);
}

#[test]
fn a_closed_new_block_is_skipped() {
    let src = "val p = new A {\n  def x = 1\n}\nval q = {\n  head()\n";
    assert!(bases(src, 5).is_empty());
}

#[test]
fn nested_open_blocks_name_the_inner_first() {
    let src = "new Outer {\n  new Inner {\n    head()\n";
    assert_eq!(bases(src, 3), vec!["Inner", "Outer"]);
}

#[test]
fn only_the_site_line_and_the_399_above_it_are_read() {
    let src = format!("new Far {{\n{}head()\n", "x\n".repeat(399));
    assert!(bases(&src, 401).is_empty());
    let src = format!("new Near {{\n{}head()\n", "x\n".repeat(398));
    assert_eq!(bases(&src, 400), vec!["Near"]);
}
