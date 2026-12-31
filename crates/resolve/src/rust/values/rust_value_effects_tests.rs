// codechi:test zut
use super::rust_value_effects;

#[test]
fn await_and_unwrap_steps_are_counted_in_their_written_order() {
    assert_eq!(
        rust_value_effects(" conn.next().await? "),
        ("conn.next()", 1, 1)
    );
    assert_eq!(
        rust_value_effects("conn.result().unwrap().expect(\"required\")"),
        ("conn.result()", 2, 0)
    );
    assert_eq!(rust_value_effects("plain"), ("plain", 0, 0));
}
