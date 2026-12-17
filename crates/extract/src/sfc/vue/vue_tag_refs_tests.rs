// codechi:test zut
use super::vue_tag_refs;

fn refs(src: &[u8]) -> Vec<(String, u32, u32)> {
    vue_tag_refs(src, "component:c", "Host.vue").into_iter().map(|r| (r.reference_name, r.line, r.column)).collect()
}

/// The fork's "should extract component usages from the Vue template (PascalCase + kebab, skipping built-ins)".
#[test]
fn pascal_and_kebab_tags_without_built_ins_or_html() {
    let src = b"<template>\n  <div class=\"wrap\">\n    <UserCard :user=\"u\" />\n    <my-button>Click</my-button>\n    <Transition><span>x</span></Transition>\n    <keep-alive/>\n  </div>\n</template>\n\n<script setup lang=\"ts\">\nimport UserCard from './UserCard.vue';\n</script>\n";
    assert_eq!(refs(src), [("UserCard".into(), 3, 5), ("MyButton".into(), 4, 5)]);
}

#[test]
fn script_and_style_lines_are_skipped() {
    assert!(refs(b"<script>\nconst a = '<Fake/>'\n</script>\n<style>\n<Also/>\n</style>").is_empty());
}

#[test]
fn a_tag_after_a_self_closing_script_is_reported() {
    let src = b"<template>\n  <script src=\"./legacy.js\" />\n  <UserCard />\n</template>\n<script setup>\nconst a = 1\n</script>\n";
    assert_eq!(refs(src), [("UserCard".into(), 3, 3)]);
}
