// codechi:test rit
//! `CppTemplateMemo`: a resolver's memo starts with no declaration read.

use super::cpp_template_memo::CppTemplateMemo;

#[test]
fn zut_template_memo_starts_empty() {
    assert!(CppTemplateMemo::default().by_node.borrow().is_empty());
}
