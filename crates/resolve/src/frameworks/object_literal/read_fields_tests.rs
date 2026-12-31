// codechi:test zut
use super::read_fields;

// Fork object-literal.ts:77-122: only the first occurrence of a key is kept.
#[test]
fn zut_duplicate_keys_keep_the_first_value() {
    let source = "{path: '/one', path: '/two'}";
    let fields = read_fields(source, 0, 27);
    assert_eq!(fields["path"].text, " '/one'");
    assert_eq!(fields["path"].at, 1);
}

#[test]
fn zut_nested_values_and_strings_do_not_leak_fields() {
    let source = "{meta: {path: 'x,y'}, component: () => import('a,b'), path: '/ok'}";
    let fields = read_fields(source, 0, source.len() - 1);
    assert_eq!(fields.len(), 3);
    assert_eq!(fields["meta"].text, " {path: 'x,y'}");
    assert_eq!(fields["component"].text, " () => import('a,b')");
    assert_eq!(fields["path"].text, " '/ok'");
}

#[test]
fn zut_field_offset_is_the_byte_offset_of_its_key() {
    let source = "{é, path: '/x'}";
    let fields = read_fields(source, 0, source.len() - 1);
    assert_eq!(fields["path"].at, 5);
}
