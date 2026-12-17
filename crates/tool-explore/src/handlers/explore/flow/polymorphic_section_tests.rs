// codechi:test rit
use super::{polymorphic_section, ExploreFlow};
use ::shared::{Language, Node, NodeKind};
use std::cell::Cell;

fn node(name: &str) -> Node {
    Node {
        id: name.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: name.into(),
        file_path: "src/a.ts".into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn flow(named: &[&str], dynamic_named: &[&str]) -> ExploreFlow {
    ExploreFlow {
        named: named.iter().map(|name| node(name)).collect(),
        dynamic_named: dynamic_named.iter().map(|name| node(name)).collect(),
        ..Default::default()
    }
}

#[test]
fn one_named_and_two_dynamic_unfocused_do_not_build() {
    let flow = flow(&["a"], &["b", "c"]);
    let calls = Cell::new(0);
    let result = polymorphic_section(&flow, None, |_| {
        calls.set(calls.get() + 1);
        "marker".to_string()
    });
    assert_eq!(result, "");
    assert_eq!(calls.get(), 0);
}

#[test]
fn two_named_unfocused_build_once_and_return_the_section() {
    let flow = flow(&["a", "b"], &[]);
    let calls = Cell::new(0);
    let result = polymorphic_section(&flow, None, |received| {
        assert!(std::ptr::eq(received, &flow));
        calls.set(calls.get() + 1);
        "marker".to_string()
    });
    assert_eq!(result, "marker");
    assert_eq!(calls.get(), 1);
}

#[test]
fn two_named_with_focus_do_not_build() {
    let flow = flow(&["a", "b"], &[]);
    let prefixes = ["src".to_string()];
    let calls = Cell::new(0);
    let result = polymorphic_section(&flow, Some(&prefixes), |_| {
        calls.set(calls.get() + 1);
        "marker".to_string()
    });
    assert_eq!(result, "");
    assert_eq!(calls.get(), 0);
}

#[test]
fn zero_named_and_three_dynamic_unfocused_do_not_build() {
    let flow = flow(&[], &["a", "b", "c"]);
    let calls = Cell::new(0);
    let result = polymorphic_section(&flow, None, |_| {
        calls.set(calls.get() + 1);
        "marker".to_string()
    });
    assert_eq!(result, "");
    assert_eq!(calls.get(), 0);
}

#[test]
fn two_named_with_empty_focus_slice_do_not_build() {
    let flow = flow(&["a", "b"], &[]);
    let calls = Cell::new(0);
    let result = polymorphic_section(&flow, Some(&[]), |_| {
        calls.set(calls.get() + 1);
        "marker".to_string()
    });
    assert_eq!(result, "");
    assert_eq!(calls.get(), 0);
}
