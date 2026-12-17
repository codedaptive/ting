// codechi:test rit
//! Fork `name-matcher.ts:5113-5131`: an owner's distance in the hierarchy, an extension's `on` rank, or none.

use std::collections::HashMap;

use super::dart_member_depth::dart_member_depth;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn hierarchy(items: &[(&str, u32)]) -> HashMap<String, u32> {
    items.iter().map(|(n, d)| ((*n).to_owned(), *d)).collect()
}

fn method(qualified: &str, file: &str, line: u32) -> Node {
    let mut n = node("m", NodeKind::Method, "m", qualified, file, Language::Dart, line);
    n.end_line = line;
    n
}

#[test]
fn an_unowned_member_is_at_depth_zero() {
    let ctx = MemoryContext::default();
    assert_eq!(dart_member_depth(&method("m", "a.dart", 1), &hierarchy(&[]), &ctx), Some(0));
}

#[test]
fn an_owner_in_the_hierarchy_is_at_its_distance() {
    let ctx = MemoryContext::default();
    let around = hierarchy(&[("MyCubit", 0), ("Cubit", 1), ("BlocBase", 2)]);
    assert_eq!(dart_member_depth(&method("BlocBase::emit", "b.dart", 2), &around, &ctx), Some(2));
}

#[test]
fn an_owner_outside_the_hierarchy_is_out_of_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("c.dart", "class Context {\n  bool equals(a, b) => a == b;\n}\n");
    ctx.add_node(node("ctx", NodeKind::Class, "Context", "Context", "c.dart", Language::Dart, 1));
    let around = hierarchy(&[("Widget", 0)]);
    assert_eq!(dart_member_depth(&method("Context::equals", "c.dart", 2), &around, &ctx), None);
}

#[test]
fn an_extension_on_a_hierarchy_type_ranks_past_every_real_member() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("x.dart", "extension Req on AnyNotifier<int> {\n  void requireElement() {}\n}\n");
    ctx.add_node(node("x", NodeKind::Class, "Req", "Req", "x.dart", Language::Dart, 1));
    let around = hierarchy(&[("MyNotifier", 0), ("AnyNotifier", 2)]);
    assert_eq!(dart_member_depth(&method("Req::requireElement", "x.dart", 2), &around, &ctx), Some(1002));
}

#[test]
fn an_extension_on_a_type_outside_the_hierarchy_is_out_of_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("x.dart", "extension Req on Other {\n  void requireElement() {}\n}\n");
    ctx.add_node(node("x", NodeKind::Class, "Req", "Req", "x.dart", Language::Dart, 1));
    let around = hierarchy(&[("MyNotifier", 0)]);
    assert_eq!(dart_member_depth(&method("Req::requireElement", "x.dart", 2), &around, &ctx), None);
}

#[test]
fn an_owner_declaration_that_does_not_hold_the_member_is_not_read() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("x.dart", "extension Req on AnyNotifier {}\n\n\n\n\n\n\n\n\n\n\n\n\nvoid requireElement() {}\n");
    ctx.add_node(node("x", NodeKind::Class, "Req", "Req", "x.dart", Language::Dart, 1));
    let around = hierarchy(&[("AnyNotifier", 1)]);
    assert_eq!(dart_member_depth(&method("Req::requireElement", "x.dart", 14), &around, &ctx), None);
}
