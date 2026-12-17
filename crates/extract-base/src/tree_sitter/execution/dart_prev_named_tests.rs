// codechi:test zit
//! `dart_prev_named` on native Dart parses (fork 4fdda779 languages/dart.ts:142-156).

use super::dart_prev_named::dart_prev_named;
use crate::tree_sitter::members_types::sibling_test_support::{find, with_syntax};

fn before_selector(source: &str) -> Option<String> {
    let mut text = None;
    with_syntax("dart", source, |root| {
        text = dart_prev_named(find(root, "selector").unwrap()).map(|p| source[p.byte_range()].to_string());
    });
    text
}

#[test]
fn zut_the_named_sibling_in_front_is_returned() {
    assert_eq!(before_selector("void f(s) {\n  var a = s.area;\n}\n").as_deref(), Some("s"));
}

#[test]
fn zut_line_and_block_comments_are_passed_over() {
    assert_eq!(before_selector("void f(s) {\n  var a = s //\n      .area;\n}\n").as_deref(), Some("s"));
    assert_eq!(before_selector("void f(s) {\n  var a = s /* c */ .area;\n}\n").as_deref(), Some("s"));
}
