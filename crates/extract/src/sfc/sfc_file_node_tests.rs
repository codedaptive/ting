// codechi:test zut
use super::sfc_file_node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn spans_the_whole_file_with_the_kernel_file_id() {
    let node = sfc_file_node("pages/index.vue", b"<template>\n</template>\n", Language::Vue, 5);
    assert_eq!(node.id, "file:pages/index.vue");
    assert_eq!((node.kind, node.name.as_str(), node.qualified_name.as_str()), (NodeKind::File, "index.vue", "pages/index.vue"));
    assert_eq!((node.start_line, node.end_line, node.start_column, node.end_column), (1, 3, 0, 0));
    assert_eq!((node.language, node.is_exported, node.updated_at), (Language::Vue, Some(false), 5));
}

#[test]
fn names_a_bare_path_and_an_empty_text_has_one_line() {
    let node = sfc_file_node("App.svelte", b"", Language::Svelte, 0);
    assert_eq!((node.name.as_str(), node.end_line), ("App.svelte", 1));
}
