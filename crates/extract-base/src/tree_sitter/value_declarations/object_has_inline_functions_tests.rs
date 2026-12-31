// codechi:test zit
use super::object_has_inline_functions::object_has_inline_functions;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;

#[test]
fn u1_sibling_object_has_inline_functions() {
 let source = "const x = { f() {} };";
 with_syntax("javascript", source, |root| { assert!(object_has_inline_functions(find(root, "object").unwrap())); });
}
