// codechi:test zit
use super::find_vue_store_collection_objects::find_vue_store_collection_objects;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_find_vue_store_collection_objects() {
 let source = "createStore({ actions: { f() {} }, getters: {} });";
 with_syntax("javascript", source, |root| { let call = find(root, "call_expression").unwrap(); assert_eq!(find_vue_store_collection_objects(call, &WalkSource::utf8(source)).len(), 2); });
}
