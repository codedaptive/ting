// codechi:test zit
//! `dart_receiver_of` on native Dart parses (fork 4fdda779 languages/dart.ts:150-178).

use super::dart_receiver_of::dart_receiver_of;
use crate::tree_sitter::members_types::sibling_test_support::{find, with_syntax};

fn receiver_text(source: &str) -> Option<String> {
    let mut text = None;
    with_syntax("dart", source, |root| {
        let selector = find(root, "selector").unwrap();
        text = dart_receiver_of(selector).map(|r| source[r.byte_range()].to_string());
    });
    text
}

// Pinned (languages/dart.ts:174-177): the receiver of `.area` is the name in front of it.
#[test]
fn zut_the_receiver_is_the_node_in_front() {
    assert_eq!(receiver_text("void f(s) {\n  var a = s.area;\n}\n").as_deref(), Some("s"));
}

// Pinned (languages/dart.ts:145-156): a comment between the receiver and its selector is passed over.
#[test]
fn zut_comments_before_the_selector_are_passed_over() {
    assert_eq!(receiver_text("void f(s) {\n  var a = s /* by */ .area;\n}\n").as_deref(), Some("s"));
}
