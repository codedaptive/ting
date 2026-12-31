// codechi:test zit
use super::owner_of::owner_of;
use crate::frameworks::test_support::target;
use ::shared::NodeKind;

fn named(qualified_name: &str) -> String {
    let mut node = target("show", NodeKind::Method, "App/Widget.swift");
    node.qualified_name = qualified_name.into();
    owner_of(&node)
}

#[test]
fn zut_nested_owner_keeps_every_segment_before_the_last() {
    assert_eq!(named("Outer::Widget::show"), "Outer::Widget");
}

#[test]
fn zut_single_owner_is_the_segment_before_the_name() {
    assert_eq!(named("Widget::show"), "Widget");
}

#[test]
fn zut_name_without_separator_has_empty_owner() {
    assert_eq!(named("show"), "");
}
