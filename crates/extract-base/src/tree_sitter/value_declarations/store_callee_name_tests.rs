// codechi:test zit
use super::store_callee_name::store_callee_name;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_store_callee_name() {
 let source = "base.createStore({});";
 with_syntax("javascript", source, |root| { let call = find(root, "call_expression").unwrap(); assert_eq!(store_callee_name(call.child_by_field_name("function").unwrap(), WalkSource::utf8(source)), "createStore"); });
}
