// codechi:test zit
// Fork 4fdda779: src/extraction/languages/c-cpp.ts:169-190; __tests__/c-cpp-member-type-refs.test.ts:121-163.
use super::collect_c_type_names::collect_c_type_names;
use super::sibling_test_support::{find, with_syntax};
use std::collections::HashSet;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_standard_template_name_is_skipped_but_its_argument_is_kept() {
    let source = "std::vector<ns::Foo> items;";
    with_syntax("cpp", source, |root| {
        let node = find(root, "qualified_identifier").unwrap();
        let mut names = Vec::new();
        collect_c_type_names(node, &HashSet::new(), &WalkSource::utf8(source), &mut names);
        assert_eq!(names.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["ns::Foo"]);
    });
}
