// codechi:test zit
use super::{
    dependencies::test_support::{find, with_tree},
    owned_member,
};

#[test]
fn static_keys_but_not_computed_keys_name_functions() {
    with_tree(
        "typescript",
        "const api = { go() {}, key: () => {}, [key]: () => {}, n: 1 };",
        |root| {
            let object = find(root, "object");
            let mut cursor = object.walk();
            assert_eq!(
                object
                    .named_children(&mut cursor)
                    .filter_map(owned_member)
                    .count(),
                2
            );
        },
    );
}
