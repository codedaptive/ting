// codechi:test zut
use super::is_rust_macro_brace::is_rust_macro_brace;

fn at_brace(text: &str) -> bool {
    is_rust_macro_brace(text, text.find('{').unwrap_or(0))
}

#[test]
fn a_macro_call_or_definition_opens_macro_input() {
    for text in ["cfg_rt! {", "cfg_if::cfg_if! {", "macro_rules! items {", "x!{"] {
        assert!(at_brace(text), "{text}");
    }
}

#[test]
fn a_block_or_an_item_body_is_no_macro_input() {
    for text in ["fn f() {", "mod m {", "if a != b {", "{", "not_rules! x {"] {
        assert!(!at_brace(text), "{text}");
    }
}
