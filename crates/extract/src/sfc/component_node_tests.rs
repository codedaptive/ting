// codechi:test zut
use super::component_node;
use ::kernel::ids::node_id;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn spans_the_file_to_the_last_line_length() {
    let node = component_node("src/Card.vue", b"<template>\n  <p />", Language::Vue, "Card", 3);
    assert_eq!(node.id, node_id("src/Card.vue", "component", "Card", 1));
    assert!(node.id.starts_with("component:"));
    assert_eq!((node.kind, node.qualified_name.as_str()), (NodeKind::Component, "src/Card.vue::Card"));
    assert_eq!((node.start_line, node.end_line, node.start_column, node.end_column), (1, 2, 0, 7));
    assert_eq!(node.is_exported, Some(true));
}

#[test]
fn a_trailing_newline_ends_on_an_empty_line() {
    let node = component_node("a.astro", b"<p>a</p>\n", Language::Astro, "a", 0);
    assert_eq!((node.end_line, node.end_column), (2, 0));
}
