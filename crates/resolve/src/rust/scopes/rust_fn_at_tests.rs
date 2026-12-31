// codechi:test zit
use super::read_rust_scopes::read_rust_scopes;
use super::rust_fn_at::rust_fn_at;

#[test]
fn the_innermost_function_around_an_offset() {
    let code = "fn outer(a: u8) { fn inner() { x } y }";
    let s = read_rust_scopes(code);
    let at = |o| rust_fn_at(&s, o).map(|f| f.at);
    assert_eq!(at(code.find('x').unwrap_or(0)), Some(18));
    assert_eq!(at(code.find('y').unwrap_or(0)), Some(0));
    assert_eq!(at(code.find('a').unwrap_or(0)), Some(0));
    assert_eq!(at(2), None);
}
