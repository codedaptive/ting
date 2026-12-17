// codechi:test rit
//! `CMacroRenameMemo`: a resolver's memo starts with no header pass made and no source file read.

use super::c_macro_rename_memo::CMacroRenameMemo;

#[test]
fn zut_rename_memo_starts_empty() {
    let memo = CMacroRenameMemo::default();
    assert!(memo.headers.borrow().is_none());
    assert!(memo.sources.borrow().is_empty());
}
