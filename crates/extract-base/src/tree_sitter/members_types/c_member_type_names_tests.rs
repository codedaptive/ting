// codechi:test zit
// Fork 4fdda779: src/extraction/languages/c-cpp.ts:92-158; __tests__/c-cpp-member-type-refs.test.ts:45-99.
use super::c_member_type_names::c_member_type_names;
use super::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_holder_collects_anonymous_members_and_function_pointer_parameters() {
    let source = "struct holder { ev *value; union { ev *inside; int n; }; void (*cb)(ev *x); struct holder *next; };";
    with_syntax("c", source, |root| {
        let names = c_member_type_names(root.named_child(0).unwrap(), "holder", &WalkSource::utf8(source));
        assert_eq!(names.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["ev", "ev", "ev"]);
    });
}

#[test]
fn frey_sibling_member_function_return_counts_but_parameters_do_not() {
    let source = "class Holder { Status Open(const Slice& key); };";
    with_syntax("cpp", source, |root| {
        let names = c_member_type_names(root.named_child(0).unwrap(), "Holder", &WalkSource::utf8(source));
        assert_eq!(names.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["Status"]);
    });
}
