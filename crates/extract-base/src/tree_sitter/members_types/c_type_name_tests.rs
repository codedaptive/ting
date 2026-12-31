// codechi:test zit
//! CTypeName smoke test from fork 4fdda779: src/extraction/languages/c-cpp.ts CTypeName.

use super::c_type_name::CTypeName;
use super::sibling_test_support::with_syntax;

#[test]
fn u1_review_sibling_c_type_name_retains_name_and_syntax() {
    let source = "ev value;";
    with_syntax("c", source, |root| {
        assert!(!root.has_error());
        let node = root.named_child(0).unwrap().child_by_field_name("type").unwrap();
        let ty = CTypeName { name: "ev".into(), node };
        assert_eq!(ty.name, "ev");
        assert_eq!(ty.node, node);
        assert_eq!(ty.node.kind(), "type_identifier");
        assert_eq!(&source[ty.node.byte_range()], "ev");
    });
}
