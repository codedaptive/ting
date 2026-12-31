// codechi:test rit
//! Fork `name-matcher.ts:7691-7695`: a nested type's outer segment, else its file's last package segment.

use super::scala_type_holder::scala_type_holder;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn holder(qualified: &str, source: &str) -> String {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.scala", source);
    scala_type_holder(&node("t", NodeKind::Module, "map", qualified, "a.scala", Language::Scala, 1), &ctx)
}

#[test]
fn a_nested_type_is_held_by_its_outer_segment() {
    assert_eq!(holder("cats.Outer::Inner::map", "package x\n"), "Inner");
}

#[test]
fn a_dotted_outer_segment_gives_its_last_part() {
    assert_eq!(holder("alleycats.std::map", ""), "std");
}

#[test]
fn a_top_level_type_is_held_by_its_last_package_segment() {
    assert_eq!(holder("map", "package alleycats\npackage std.iterable\n"), "iterable");
}

#[test]
fn a_top_level_type_without_a_package_has_no_holder() {
    assert_eq!(holder("map", "object map\n"), "");
}
