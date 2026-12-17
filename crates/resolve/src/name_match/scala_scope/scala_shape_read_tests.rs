// codechi:test rit
//! Fork `name-matcher.ts:7678-7684`: a chain link, a bare name, or a line that says nothing.

use super::scala_shape::ScalaShape;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

fn shape(source: Option<&str>, name: &str, line: u32) -> ScalaShape {
    let mut ctx = MemoryContext::default();
    if let Some(source) = source {
        ctx.add_file("main.scala", source);
    }
    ScalaShape::read(&uref("caller", name, EdgeKind::Calls.into(), "main.scala", Language::Scala, line), &ctx)
}

#[test]
fn a_dot_before_the_name_is_a_chain_link_on_its_receiver() {
    assert_eq!(shape(Some("x\n  opt[Int](\"n\").action(x)\n"), "action", 2), ScalaShape::Chain("opt".into()));
}

#[test]
fn a_dot_and_spaces_before_the_name_is_a_chain_link() {
    assert_eq!(shape(Some("  fa.iterator\n    . map(f)\n"), "map", 2), ScalaShape::Chain("".into()));
}

#[test]
fn no_dot_is_bare() {
    assert_eq!(shape(Some("  helper(1).map(f)\n"), "helper", 1), ScalaShape::Bare);
}

#[test]
fn a_line_without_the_name_or_no_file_is_unread() {
    assert_eq!(shape(Some("  other(1)\n"), "helper", 1), ScalaShape::Unread);
    assert_eq!(shape(None, "helper", 1), ScalaShape::Unread);
    assert_eq!(shape(Some("helper()\n"), "helper", 9), ScalaShape::Unread);
}
