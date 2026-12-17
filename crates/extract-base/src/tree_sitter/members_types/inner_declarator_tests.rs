// codechi:test zit
// Fork 4fdda779: src/extraction/languages/c-cpp.ts:63-66.
use super::inner_declarator::inner_declarator;
use super::sibling_test_support::{find, with_syntax};

#[test]
fn frey_sibling_pointer_declarator_reaches_its_identifier() {
    let source = "int *value;";
    with_syntax("c", source, |root| {
        let pointer = find(root, "pointer_declarator").unwrap();
        let inner = inner_declarator(pointer).unwrap();
        assert_eq!(&source[inner.byte_range()], "value");
    });
}
