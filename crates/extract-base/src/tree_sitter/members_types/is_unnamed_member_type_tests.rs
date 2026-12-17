// codechi:test zit
// Fork 4fdda779: src/extraction/languages/c-cpp.ts:78-81.
use super::is_unnamed_member_type::is_unnamed_member_type;
use super::sibling_test_support::{find, with_syntax};

#[test]
fn frey_sibling_anonymous_union_inside_holder_is_an_unnamed_member_type() {
    let source = "struct holder { union { int x; } value; };";
    with_syntax("c", source, |root| {
        assert!(!is_unnamed_member_type(root.named_child(0).unwrap()));
        assert!(is_unnamed_member_type(find(root, "union_specifier").unwrap()));
    });
}
