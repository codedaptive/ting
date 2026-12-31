// codechi:test zut
use sha2::{Digest, Sha256};

use super::hash_content;

#[test]
fn is_the_sha256_hex_of_the_utf8_text() {
    // Node: crypto.createHash('sha256').update('').digest('hex'), and the same for 'abc'.
    assert_eq!(hash_content(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(hash_content("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn hashes_multibyte_text_as_its_utf8_bytes() {
    // Node's `update(string)` encodes the string as UTF-8: 'é' is the bytes c3 a9.
    let expected: String = Sha256::digest([0xc3, 0xa9]).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hash_content("é"), expected);
}
