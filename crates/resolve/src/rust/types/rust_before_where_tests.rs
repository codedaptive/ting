// codechi:test zut
use super::rust_before_where;
#[test]
fn only_a_keyword_is_cut_at_a_utf8_boundary() {
    assert_eq!(
        rust_before_where("impl Somewhere<Somewhere> where T: Clone"),
        "impl Somewhere<Somewhere> "
    );
    assert_eq!(
        rust_before_where("impl crate::Somewhere<T>"),
        "impl crate::Somewhere<T>"
    );
    assert_eq!(
        rust_before_where("/* Ж🦀 */ impl Somewhere where T: Clone"),
        "/* Ж🦀 */ impl Somewhere "
    );
}
