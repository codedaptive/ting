use tool_support_revision::bytes_hash;

#[test]
fn bytes_hash_matches_the_symbol_contract() {
    for (bytes, expected) in [
        (&b""[..], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (&b"abc"[..], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
    ] {
        assert_eq!(bytes_hash(bytes), expected, "{bytes:?}");
    }
}
