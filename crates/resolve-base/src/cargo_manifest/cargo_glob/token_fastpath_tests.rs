// codechi:test zut
use super::token_fastpath;

#[test]
fn cargo_glob_token_fastpath_requires_no_structural_tokens() {
    assert!(token_fastpath(&"a.*".encode_utf16().collect::<Vec<_>>()));
    assert!(!token_fastpath(&"!a.*".encode_utf16().collect::<Vec<_>>()));
    assert!(!token_fastpath(
        &"crates/a.*".encode_utf16().collect::<Vec<_>>()
    ));
}
