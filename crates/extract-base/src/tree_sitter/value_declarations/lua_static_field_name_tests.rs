// codechi:test zit
use super::lua_static_field_name::lua_static_field_name;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_lua_static_field_name() {
 let source = "local t = { [\"go\"] = function() end }";
 with_syntax("lua", source, |root| { let key = find(root, "string").unwrap(); assert_eq!(lua_static_field_name(key, true, WalkSource::utf8(source)), "go"); });
}
