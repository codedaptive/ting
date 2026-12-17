// codechi:test zut
use super::sha256_prefix::sha256_prefix;

// Expected values: the first 16 hex digits of `printf '%s' <text> | shasum -a 256`.

#[test]
fn zut_sha256_prefix_of_empty_text() {
    assert_eq!(sha256_prefix(""), "e3b0c44298fc1c14");
}

#[test]
fn zut_sha256_prefix_of_module_path() {
    assert_eq!(sha256_prefix("example.com/app"), "f1dcc2e54bf34dda");
}

#[test]
fn zut_sha256_prefix_of_abc() {
    assert_eq!(sha256_prefix("abc"), "ba7816bf8f01cfea");
}
