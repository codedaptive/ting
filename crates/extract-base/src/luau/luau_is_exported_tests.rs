// codechi:test zit
// Fork 4fdda779 languages/luau.ts: isExported examines the node's leading bytes.
use super::luau_is_exported::luau_is_exported;
use super::parse_luau_tests::{first_of_kind, parse};
use crate::tree_sitter::WalkSource;

fn exported(source: &str) -> bool {
    let tree = parse(source);
    luau_is_exported(first_of_kind(tree.root_node(), "type_definition"), &WalkSource::utf8(source))
}

#[test]
fn zut_export_type_is_exported() {
    assert!(exported("export type Vector = { x: number, y: number }"));
}

#[test]
fn zut_plain_type_is_not_exported() {
    assert!(!exported("type Handler = (msg: string) -> boolean"));
}

#[test]
fn zut_export_test_starts_at_the_node_not_the_source() {
    assert!(exported("local x = 1\nexport type Vector = { x: number, y: number }"));
}
