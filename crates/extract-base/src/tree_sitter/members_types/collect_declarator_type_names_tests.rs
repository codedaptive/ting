// codechi:test zit
// Fork 4fdda779: src/extraction/languages/c-cpp.ts:159-167; __tests__/c-cpp-member-type-refs.test.ts:57-59.
use super::collect_declarator_type_names::collect_declarator_type_names;
use super::sibling_test_support::{find, with_syntax};
use std::collections::HashSet;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_function_pointer_declarator_collects_parameter_types() {
    let source = "void (*callback)(struct client *c, value v);";
    with_syntax("c", source, |root| {
        let node = find(root, "function_declarator").unwrap();
        let mut names = Vec::new();
        collect_declarator_type_names(node, &HashSet::new(), &WalkSource::utf8(source), &mut names);
        assert_eq!(names.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), ["client", "value"]);
    });
}
