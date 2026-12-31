// codechi:test zit
//! `class_expression_head`: a class expression's text up to its body, trailing blanks removed
//! (f2b04c92 tree-sitter.ts:470-472).

use super::class_expression_head;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

fn head(source: &str) -> String {
    let mut head = String::new();
    with_syntax("typescript", source, |root| {
        let class = find(root, "class").expect("class expression");
        let body = class.child_by_field_name("body").expect("class body");
        head = class_expression_head(&WalkSource::utf8(source), class, body);
    });
    head
}

// tree-sitter.ts:470-472: the head runs from `class` to the body, its supertype clause included.
#[test]
fn the_head_runs_from_class_to_the_body() {
    assert_eq!(head("const W = class Widget extends Base {};"), "class Widget extends Base");
}

// tree-sitter.ts:471: spaces, tabs, carriage returns and newlines before the body are removed.
#[test]
fn trailing_blanks_before_the_body_are_removed() {
    assert_eq!(head("const W = class Widget \t\r\n {};"), "class Widget");
}

// tree-sitter.ts:471: only the trailing run is removed; blanks inside the head stay as written.
#[test]
fn blanks_inside_the_head_are_kept() {
    assert_eq!(head("const W = class  Widget {};"), "class  Widget");
}

// tree-sitter.ts:470-472: an anonymous class expression's head is the keyword alone.
#[test]
fn an_anonymous_class_head_is_the_keyword() {
    assert_eq!(head("register(class {});"), "class");
}
