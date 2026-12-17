// codechi:test rit
//! The decided shapes of a JVM typed-receiver call that the `match_reference` integration tests leave out.

use super::match_jvm_receiver_call::match_jvm_receiver_call;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

struct Row {
    language: Language,
    source: &'static str,
    reference: &'static str,
    kind: EdgeKind,
    /// A type node (id, name) and a method node (id, qualified name) elsewhere in the project.
    extra_type: Option<&'static str>,
    extra_method: Option<(&'static str, &'static str)>,
    expected: Option<Option<&'static str>>,
}

fn decide(row: &Row) -> Option<Option<String>> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("F", row.source);
    ctx.add_node(node("cls", NodeKind::Class, "C", "C", "F", row.language, 1));
    ctx.add_node(node("run", NodeKind::Method, "run", "C::run", "F", row.language, 2));
    if let Some(name) = row.extra_type {
        ctx.add_node(node("type", NodeKind::Class, name, &format!("pkg::{name}"), "G", row.language, 1));
    }
    if let Some((name, qualified)) = row.extra_method {
        ctx.add_node(node("method", NodeKind::Method, name, qualified, "G", row.language, 2));
    }
    let r = uref("run", row.reference, row.kind.into(), "F", row.language, 3);
    match_jvm_receiver_call(&r, &ctx, &SwiftMemo::default()).map(|d| d.map(|m| m.target_node_id))
}

#[test]
fn decides_or_leaves_the_call_by_its_shape_and_declared_type() {
    let java = |source, reference, extra_type, extra_method, expected| Row {
        language: Language::Java, source, reference, kind: EdgeKind::Calls, extra_type, extra_method, expected,
    };
    let rows = [
        // Not a call: left to the later strategies even with a typed receiver.
        Row { kind: EdgeKind::References, ..java("class C {\n void run(Widget w) {\n  w.draw();\n }\n}", "w.draw", Some("Widget"), Some(("draw", "pkg::Widget::draw")), None) },
        // A receiver chain is not one identifier.
        java("class C {\n void run() {\n  a.b.c();\n }\n}", "a.b.c", None, None, None),
        // A field of a primitive type has no project method.
        java("class C {\n void run() {\n  count.foo();\n }\n private int count;\n}", "count.foo", None, Some(("foo", "pkg::Bag::foo")), Some(None)),
        // A short all-caps name no class is named is kept as a type parameter's; a longer one is a library type.
        java("class C {\n void run(VH holder) {\n  holder.bind();\n }\n}", "holder.bind", None, Some(("bind", "pkg::VH::bind")), Some(Some("method"))),
        java("class C {\n void run(VHXY holder) {\n  holder.bind();\n }\n}", "holder.bind", None, Some(("bind", "pkg::VHXY::bind")), Some(None)),
        // A type parameter is its bound; with none it has no project method.
        java("class Box<T extends Item> {\n void run(T item) {\n  item.get();\n }\n}", "item.get", Some("Item"), Some(("get", "pkg::Item::get")), Some(Some("method"))),
        java("class Box<T> {\n void run(T item) {\n  item.get();\n }\n}", "item.get", None, Some(("get", "pkg::T::get")), Some(None)),
        // Scala reads no member type: a `this.` field call is left to the later strategies.
        Row { language: Language::Scala, ..java("class C {\n def run() = {\n  this.x.go()\n }\n}", "this.x.go", None, None, None) },
    ];
    for row in &rows {
        let expected = row.expected.map(|d| d.map(String::from));
        assert_eq!(decide(row), expected, "{}", row.reference);
    }
}
