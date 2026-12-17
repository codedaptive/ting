// codechi:test zit
use super::find_rtk_endpoints_object::find_rtk_endpoints_object;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_find_rtk_endpoints_object() {
 let source = "createApi({ endpoints: b => ({ x: b.query({}) }) });";
 with_syntax("javascript", source, |root| { let call = find(root, "call_expression").unwrap(); assert_eq!(find_rtk_endpoints_object(call, &WalkSource::utf8(source)).unwrap().kind(), "object"); });
}
