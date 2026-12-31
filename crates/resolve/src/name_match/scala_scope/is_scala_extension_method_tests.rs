// codechi:test rit
//! Fork `name-matcher.ts:7783-7786`: an `extension` line at most three lines above the function, or on it.

use super::is_scala_extension_method::is_scala_extension_method;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn at(source: &str, line: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("ops.scala", source);
    is_scala_extension_method(&node("f", NodeKind::Function, "map", "map", "ops.scala", Language::Scala, line), &ctx)
}

#[test]
fn a_function_under_an_extension_line_is_one() {
    assert!(at("object Ops {\n  extension (xs: List[Int])\n    def map(f: Int) = xs\n}\n", 3));
}

#[test]
fn an_extension_four_lines_up_is_too_far() {
    assert!(!at("extension (xs: List[Int])\n  // a\n  // b\n  // c\n  def map(f: Int) = xs\n", 5));
}

#[test]
fn an_extension_three_lines_up_counts() {
    assert!(at("extension (xs: List[Int])\n  // a\n  // b\n  def map(f: Int) = xs\n", 4));
}

#[test]
fn a_word_that_starts_with_extension_is_not_one() {
    assert!(!at("extensions(xs)\ndef map(f: Int) = xs\n", 2));
}
