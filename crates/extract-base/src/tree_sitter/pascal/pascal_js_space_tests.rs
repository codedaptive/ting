// codechi:test zut
use super::PASCAL_JS_SPACE;
use regex::Regex;

// JavaScript's `/^\s$/` evaluated by node: U+FEFF, U+3000 and U+00A0 are spaces; U+0085, U+200B and `a` are not.
#[test]
fn the_class_is_javascripts_whitespace() {
    let space = Regex::new(&format!("^{PASCAL_JS_SPACE}$")).unwrap();
    for (c, expected) in [('\u{feff}', true), ('\u{3000}', true), ('\u{a0}', true), ('\t', true), ('\u{85}', false), ('\u{200b}', false), ('a', false)] {
        assert_eq!(space.is_match(&c.to_string()), expected, "U+{:04X}", c as u32);
    }
}
