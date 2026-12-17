// codechi:test rit
use super::objc_message_selector;
use super::test_support::map_all;
use ::extract_base::tree_sitter::WalkSource;

// tree-sitter.ts message_expression: every keyword with a `:` when the message has one; else the single keyword.
#[test]
fn zut_selectors_keep_every_keyword_and_the_single_keyword_colon() {
    let source = "void f(void) {\n  [obj a:1 b:2 c:3];\n  [c reset];\n  [c storeImage:k];\n}\n";
    let selectors = map_all(source, "message_expression", |n| objc_message_selector(n, &WalkSource::utf8(source)));
    assert_eq!(
        selectors,
        [Some("a:b:c:".to_string()), Some("reset".to_string()), Some("storeImage:".to_string())]
    );
}
