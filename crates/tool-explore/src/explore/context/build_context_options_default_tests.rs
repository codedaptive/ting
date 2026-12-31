// codechi:test zit
use super::*;
#[test]
fn defaults_match_the_builder() {
    let o = BuildContextOptions::default();
    assert_eq!(
        (o.max_code_blocks, o.max_code_block_size, o.include_code),
        (5, 1500, true)
    );
}
