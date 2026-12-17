// codechi:test zut
use super::key_opens_element::key_opens_element;

#[test]
fn plain_quoted_and_computed_keys_open_an_element() {
    // 4fdda779 callback-synthesizer.ts:2506-2516: `{ key:`, `'key':`, `[key]:`.
    assert!(key_opens_element("{ key: V }", 5));
    assert!(key_opens_element("{ 'k': V }", 5));
    assert!(key_opens_element("{ [k]: V }", 5));
    assert!(key_opens_element("{ a: 1, b: V }", 9));
}

#[test]
fn a_colon_after_anything_else_does_not() {
    // 4fdda779 callback-synthesizer.ts:2514-2515: the key must follow `{` or `,`.
    assert!(!key_opens_element("f(a: V)", 3));
    assert!(!key_opens_element("x ? y : z", 6));
}
