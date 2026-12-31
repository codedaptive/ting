// codechi:test rit
//! The classes `@property … Type *name` declarations give. Expected values from fork name-matcher.ts:8452-8462.

use super::objc_declared_property_types::objc_declared_property_types;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

/// One file per declaration line, each with a property node named `name` on its line 2.
fn declared(name: &str, lines: &[&str]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (i, line) in lines.iter().enumerate() {
        let file = format!("P{i}.h");
        ctx.add_file(&file, &format!("@interface P{i}\n{line}\n@end\n"));
        let qualified = format!("P{i}::{name}");
        ctx.add_node(node(&format!("p{i}"), NodeKind::Property, name, &qualified, &file, Language::Objc, 2));
    }
    ctx
}

#[test]
fn zut_an_attributed_property_gives_its_class() {
    let ctx = declared("thing", &["@property (nonatomic, strong) Derived *thing;"]);
    assert_eq!(objc_declared_property_types("thing", &ctx), ["Derived"]);
}

#[test]
fn zut_property_whitespace_uses_javascript_semantics() {
    let mut failures = Vec::new();
    for (row, line, expected) in [
        ("U+FEFF", "@property\u{FEFF}Derived *thing;", &["Derived"][..]),
        ("U+0085", "@property\u{85}Derived *thing;", &[][..]),
    ] {
        let ctx = declared("thing", &[line]);
        let actual = objc_declared_property_types("thing", &ctx);
        if actual != expected {
            failures.push((row, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (row, expected, actual): {failures:?}");
}

#[test]
fn zut_generic_arguments_and_nullability_are_passed_over() {
    let ctx = declared("items", &["@property (nonatomic, copy) NSArray<NSString *> * _Nullable items;"]);
    assert_eq!(objc_declared_property_types("items", &ctx), ["NSArray"]);
}

#[test]
fn zut_a_longer_property_name_on_the_line_gives_nothing() {
    let ctx = declared("thing", &["@property (nonatomic) Derived *thingy;"]);
    assert!(objc_declared_property_types("thing", &ctx).is_empty());
}

#[test]
fn zut_a_lowercase_or_unstarred_type_gives_nothing() {
    let lines = ["@property (nonatomic) id thing;", "@property int thing;", "@property derived *thing;"];
    let ctx = declared("thing", &lines);
    assert!(objc_declared_property_types("thing", &ctx).is_empty());
}

#[test]
fn zut_types_come_once_each_in_node_order() {
    let lines = ["@property Zeta *thing;", "@property Alpha *thing;", "@property (weak) Zeta *thing;"];
    let ctx = declared("thing", &lines);
    assert_eq!(objc_declared_property_types("thing", &ctx), ["Zeta", "Alpha"]);
}

#[test]
fn zut_a_later_declaration_on_the_line_names_the_type() {
    // The fork's pattern ends in the name, so it matches at the second `@property`, not the first.
    let ctx = declared("thing", &["@property Other *other; @property Derived *thing;"]);
    assert_eq!(objc_declared_property_types("thing", &ctx), ["Derived"]);
}

#[test]
fn zut_a_property_named_like_a_nullability_word_still_matches() {
    // The fork backtracks out of the optional `_Nullable ` when the name itself is `_Nullable`.
    let ctx = declared("_Nullable", &["@property Derived * _Nullable;"]);
    assert_eq!(objc_declared_property_types("_Nullable", &ctx), ["Derived"]);
}

#[test]
fn zut_only_objective_c_property_nodes_are_read() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("P.h", "@interface P\n@property Derived *thing;\n@end\n");
    ctx.add_node(node("m", NodeKind::Method, "thing", "P::thing", "P.h", Language::Objc, 2));
    ctx.add_node(node("s", NodeKind::Property, "thing", "P::thing", "P.h", Language::Swift, 2));
    assert!(objc_declared_property_types("thing", &ctx).is_empty());
    ctx.add_node(node("p", NodeKind::Property, "thing", "P::thing", "P.h", Language::Objc, 2));
    assert_eq!(objc_declared_property_types("thing", &ctx), ["Derived"]);
}
