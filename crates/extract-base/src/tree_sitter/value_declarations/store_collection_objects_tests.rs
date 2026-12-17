// codechi:test zit
use super::store_collection_objects::store_collection_objects;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_store_collection_objects() {
 let source = "const x = { actions: {}, getters: {}, mutations: {} };";
 with_syntax("javascript", source, |root| { assert_eq!(store_collection_objects(find(root, "object").unwrap(), &WalkSource::utf8(source)).len(), 3); });
}
