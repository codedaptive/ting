// codechi:test zit
use super::pascal_probe_tests_support::with_pascal;
use crate::markup::markup_node;
use ::shared::{Language, NodeKind};
use std::collections::HashSet;

fn add(ctx: &mut super::super::ExtractorContext, kind: NodeKind, name: &str, qualified_name: &str) {
    let id = format!("{}:{qualified_name}", kind.as_str());
    ctx.result.nodes.push(markup_node(id, kind, name, qualified_name.into(), "Test.pas", Language::Pascal, 0));
}

fn set(names: &[&str]) -> HashSet<String> {
    names.iter().map(|name| name.to_string()).collect()
}

// tree-sitter.ts:10146-10163: every enum member; the class's own fields, properties and constants (a generic class's
// too, its arguments left out), not a nested type's nor another class's; the unit's variables and constants; no
// routine. A routine of no class sees the members and the unit's data only.
#[test]
fn the_classes_own_data_and_the_units() {
    let (foo, none) = with_pascal("program P;\nbegin\nend.", |ctx, _| {
        add(ctx, NodeKind::Field, "FCount", "TFoo::FCount");
        add(ctx, NodeKind::Property, "Size", "TFoo::Size");
        add(ctx, NodeKind::Field, "FItems", "TFoo<T>::FItems");
        add(ctx, NodeKind::Constant, "Deep", "TFoo::TInner::Deep");
        add(ctx, NodeKind::Field, "FOther", "TBar::FOther");
        add(ctx, NodeKind::Variable, "GVar", "GVar");
        add(ctx, NodeKind::Constant, "Limit", "Limit");
        add(ctx, NodeKind::EnumMember, "clRed", "TColor::clRed");
        add(ctx, NodeKind::Method, "Run", "TFoo::Run");
        (ctx.pascal_data_names(Some("tfoo")).clone(), ctx.pascal_data_names(None).clone())
    });
    assert_eq!(foo, set(&["fcount", "size", "fitems", "gvar", "limit", "clred"]));
    assert_eq!(none, set(&["gvar", "limit", "clred"]));
}

// tree-sitter.ts:10148-10149, 10162: a class's set is built at its first ask and kept; an empty class is no class.
#[test]
fn a_classes_set_is_kept_from_its_first_ask() {
    let (first, later, empty) = with_pascal("program P;\nbegin\nend.", |ctx, _| {
        add(ctx, NodeKind::Variable, "GVar", "GVar");
        let first = ctx.pascal_data_names(Some("TFoo")).clone();
        add(ctx, NodeKind::Variable, "Late", "Late");
        (first, ctx.pascal_data_names(Some("TFoo")).clone(), ctx.pascal_data_names(Some("")).clone())
    });
    assert_eq!(first, set(&["gvar"]));
    assert_eq!(later, set(&["gvar"]));
    assert_eq!(empty, set(&["gvar", "late"]));
}
