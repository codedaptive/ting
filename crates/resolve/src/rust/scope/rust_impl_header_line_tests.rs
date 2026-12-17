// codechi:test zut
use super::rust_impl_header_line::rust_impl_header_line;

fn lines(text: &str) -> Vec<String> {
    text.lines().map(String::from).collect()
}

#[test]
fn the_impl_above_a_method_unless_an_item_comes_first() {
    let l = lines("impl Tr for S {\n    fn a() {}\n\n    fn b() {}\n}\nfn free() {}\n    fn nested() {}\n");
    assert_eq!(rust_impl_header_line(&l, 2), Some(0));
    assert_eq!(rust_impl_header_line(&l, 4), Some(0));
    assert_eq!(rust_impl_header_line(&l, 7), None);
    assert_eq!(rust_impl_header_line(&l, 1), None);
}
