// codechi:test zit
use super::lua_assignment_target::lua_assignment_target;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_lua_assignment_target() {
 let source = "M.go = function() end";
 with_syntax("lua", source, |root| { let target = find(root, "dot_index_expression").unwrap(); assert_eq!(lua_assignment_target(target, &WalkSource::utf8(source)).unwrap(), ("go".into(), Some("M".into()), "M.go".into())); });
}
