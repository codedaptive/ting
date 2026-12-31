// codechi:test zit
// Fork 4fdda779: src/extraction/languages/c-cpp.ts:122-133; __tests__/c-cpp-member-type-refs.test.ts:35-48.
use super::c_alias_type_names::c_alias_type_names;
use super::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

#[test]
fn frey_sibling_alias_references_its_target_but_not_its_own_name() {
    for (source, name, expected) in [("typedef struct redisObject robj;", "robj", vec!["redisObject"]),
        ("typedef struct dict dict;", "dict", vec![])] {
        with_syntax("c", source, |root| {
            let names = c_alias_type_names(root.named_child(0).unwrap(), name, &WalkSource::utf8(source));
            assert_eq!(names.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), expected);
        });
    }
}
