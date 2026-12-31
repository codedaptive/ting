// codechi:test zut
use super::oversize_stamp;

#[test]
fn is_a_function_of_size_alone() {
    assert_eq!(oversize_stamp(1_048_577), "ccting:oversize:1048577");
    assert_eq!(oversize_stamp(0), "ccting:oversize:0");
}
