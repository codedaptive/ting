// codechi:test zit
use super::rust_block_at::rust_block_at;
use super::rust_mod_block::RustModBlock;

fn block(name: &str, open: usize, close: usize, parent: Option<usize>) -> RustModBlock {
    RustModBlock { name: name.into(), open, close, parent }
}

#[test]
fn the_innermost_module_holding_the_offset() {
    let blocks = [block("a", 6, 30, None), block("b", 10, 20, Some(0)), block("c", 40, 50, None)];
    assert_eq!(rust_block_at(&blocks, 2), None);
    assert_eq!(rust_block_at(&blocks, 6), Some(0));
    assert_eq!(rust_block_at(&blocks, 15), Some(1));
    assert_eq!(rust_block_at(&blocks, 25), Some(0));
    assert_eq!(rust_block_at(&blocks, 35), None);
    assert_eq!(rust_block_at(&blocks, 45), Some(2));
}
