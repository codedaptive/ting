// codechi:test rit
//! The text a declaration's parameters are read from.

use super::declaration_head::declaration_head;
use crate::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

fn lines(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("l{i}")).collect()
}

fn decl(start: u32, end: u32) -> ::shared::Node {
    let mut n = node(
        "d",
        NodeKind::Function,
        "d",
        "d",
        "a.rs",
        Language::Rust,
        start,
    );
    n.end_line = end;
    n
}

#[test]
fn from_the_first_line_to_the_end_line() {
    assert_eq!(declaration_head(&decl(2, 3), &lines(5)), "l2\nl3");
}

#[test]
fn at_most_forty_lines() {
    assert_eq!(
        declaration_head(&decl(1, 100), &lines(100)).lines().count(),
        40
    );
}

#[test]
fn never_past_the_file_and_never_a_panic_on_a_bad_range() {
    assert_eq!(declaration_head(&decl(4, 9), &lines(5)), "l4\nl5");
    assert_eq!(declaration_head(&decl(9, 12), &lines(5)), "");
    assert_eq!(declaration_head(&decl(0, 1), &lines(5)), "l1");
}
