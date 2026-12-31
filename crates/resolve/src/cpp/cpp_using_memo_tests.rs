// codechi:test rit
//! `CppUsingMemo`: a resolver's memo starts with no file read.

use super::cpp_using_memo::CppUsingMemo;

#[test]
fn zut_using_memo_starts_empty() {
    let memo = CppUsingMemo::default();
    assert!(memo.records.borrow().is_empty());
    assert!(memo.namespace_aliases.borrow().is_none());
}
