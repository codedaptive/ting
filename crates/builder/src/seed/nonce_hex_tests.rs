// codechi:test zut
use super::nonce_hex;

#[test]
fn encodes_sixteen_bytes_as_lowercase_hex() {
    assert_eq!(nonce_hex(&[0; 16]), "00000000000000000000000000000000");
    assert_eq!(nonce_hex(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
        "000102030405060708090a0b0c0d0e0f");
    assert_eq!(nonce_hex(&[0xff; 16]), "ffffffffffffffffffffffffffffffff");
}
