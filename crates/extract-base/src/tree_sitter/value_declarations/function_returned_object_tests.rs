// codechi:test zit
use super::function_returned_object::function_returned_object;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;

#[test]
fn u1_sibling_function_returned_object() {
 let source = "const f = () => ({ x: 1 });";
 with_syntax("javascript", source, |root| { let function = find(root, "arrow_function").unwrap(); assert_eq!(function_returned_object(function).unwrap().kind(), "object"); });
}
