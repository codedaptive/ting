// codechi:test zut
use super::open_blocks::{open_blocks, Opener};

fn open(s: &str) -> Option<Vec<(usize, Opener)>> {
    let units: Vec<u16> = s.encode_utf16().collect();
    open_blocks(&units, 0, units.len())
}

#[test]
fn open_blocks_lists_what_stays_open_in_order() {
    assert_eq!(
        open(" Begin try X; end; ASM case"),
        Some(vec![(1, Opener::Begin), (19, Opener::Asm), (23, Opener::Other)])
    );
}

#[test]
fn open_blocks_is_empty_when_everything_closes() {
    assert_eq!(open(" begin end; record end; 'begin' {asm}"), Some(vec![]));
}

#[test]
fn open_blocks_is_none_when_a_block_closes_unopened() {
    assert_eq!(open(" begin end; end"), None);
}
