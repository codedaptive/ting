// codechi:test zit
use super::object_owner_path::object_owner_path;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn u1_sibling_object_owner_path() {
 let source = "App.utils = {};";
 with_syntax("javascript", source, |root| { let assignment = find(root, "assignment_expression").unwrap(); assert_eq!(object_owner_path(assignment.child_by_field_name("left").unwrap(), &WalkSource::utf8(source)).unwrap(), ["App", "utils"]); });
}
