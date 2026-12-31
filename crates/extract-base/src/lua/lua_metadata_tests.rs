// codechi:test zit
// Fork 4fdda779 languages/lua.ts:86-89: the signature is the parameter list; Lua sets no export flag.
use super::parse_lua_tests::{first_of_kind, parse};
use super::LuaExtractor;
use crate::tree_sitter::MetadataHooks;
use crate::tree_sitter::WalkSource;

#[test]
fn zut_the_signature_hook_gives_the_parameters() {
    let source = "local function f(a, b) end";
    let tree = parse(source);
    let declaration = first_of_kind(tree.root_node(), "function_declaration");
    assert_eq!(LuaExtractor.signature(declaration, &WalkSource::utf8(source)).as_deref(), Some("(a, b)"));
}

#[test]
fn zut_lua_has_no_export_flag() {
    let source = "function f() end";
    let tree = parse(source);
    assert_eq!(LuaExtractor.is_exported(first_of_kind(tree.root_node(), "function_declaration"), &WalkSource::utf8(source)), None);
}
