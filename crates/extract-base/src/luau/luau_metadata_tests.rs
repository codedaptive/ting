// codechi:test zit
// Fork 4fdda779 languages/luau.ts:23 and 26-35: typed signatures and the `export type` flag.
use super::parse_luau_tests::{first_of_kind, parse};
use super::LuauExtractor;
use crate::tree_sitter::MetadataHooks;
use crate::tree_sitter::WalkSource;

#[test]
fn zut_the_signature_hook_adds_the_return_type() {
    let source = "function f(x: number): string return tostring(x) end";
    let tree = parse(source);
    let declaration = first_of_kind(tree.root_node(), "function_declaration");
    assert_eq!(LuauExtractor.signature(declaration, &WalkSource::utf8(source)).as_deref(), Some("(x: number): string"));
}

#[test]
fn zut_the_export_hook_answers_for_every_node() {
    let source = "export type A = number\ntype B = string\n";
    let tree = parse(source);
    let root = tree.root_node();
    let flags: Vec<_> = root.named_children(&mut root.walk()).map(|n| LuauExtractor.is_exported(n, &WalkSource::utf8(source))).collect();
    assert_eq!(flags, [Some(true), Some(false)]);
}
