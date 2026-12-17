// codechi:test zit
//! `block_end` is where a bracket closes.

use super::block_end::block_end;
use super::brackets::Brackets;

// Fork dart-local-scope.ts:394-397: the offset of the close.
#[test]
fn zut_closed_block_ends_at_its_close() {
    let b = Brackets { at: vec![0, 2], partner: vec![Some(1), Some(0)], parent: vec![None, None] };
    assert_eq!(block_end(b"{x}", &b, 0), 2);
}

// Fork dart-local-scope.ts:394-397: a block that never closes ends with the code.
#[test]
fn zut_unclosed_block_ends_at_the_end() {
    let b = Brackets { at: vec![0], partner: vec![None], parent: vec![None] };
    assert_eq!(block_end(b"{xy", &b, 0), 3);
}
