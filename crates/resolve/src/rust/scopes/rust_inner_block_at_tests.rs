// codechi:test zit
use super::read_rust_scopes::read_rust_scopes;
use super::rust_inner_block_at::rust_inner_block_at;

#[test]
fn the_block_around_an_offset_of_a_read_file() {
    let s = read_rust_scopes("fn f() { { x } }");
    assert_eq!(rust_inner_block_at(&s, 12), Some((9, 13)));
    assert_eq!(rust_inner_block_at(&s, 15), Some((7, 15)));
    assert_eq!(rust_inner_block_at(&s, 2), None);
}
