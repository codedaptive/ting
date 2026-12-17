// codechi:test zit
use super::find_initializer_returned_object::find_initializer_returned_object;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;

#[test]
fn u1_sibling_find_initializer_returned_object() {
 let source = "const x = create(() => ({ x: 1 }));";
 with_syntax("javascript", source, |root| { let call = find(root, "call_expression").unwrap(); assert_eq!(find_initializer_returned_object(call, 0).unwrap().kind(), "object"); });
}
