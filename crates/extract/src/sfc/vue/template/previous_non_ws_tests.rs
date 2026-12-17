// codechi:test zut
use super::previous_non_ws;

#[test]
fn finds_the_last_non_space_before() {
    assert_eq!(previous_non_ws(b"(a)  =>", 5, 0), Some(2));
    assert_eq!(previous_non_ws(b"x   =>", 4, 1), None, "not before `floor`");
    assert_eq!(previous_non_ws(b"=>", 0, 0), None);
}
