// codechi:test zut
//! `sorted_utf8_names` retains valid UTF-8 names in ascending order and drops invalid names.

use super::sorted_utf8_names::sorted_utf8_names;
use std::ffi::OsString;

#[test]
fn zut_sorted_utf8_names_sorts_out_of_order_names() {
    assert_eq!(
        sorted_utf8_names(["src", "b", "a", "lib", "B"].map(OsString::from)),
        ["B", "a", "b", "lib", "src"]
    );
}

#[cfg(unix)]
#[test]
fn zut_sorted_utf8_names_drops_invalid_utf8_and_sorts_valid_names() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    assert_eq!(
        sorted_utf8_names([
            OsString::from("z"),
            OsStr::from_bytes(b"\xff").to_os_string(),
            OsString::from("a"),
        ]),
        ["a", "z"]
    );
}

#[test]
fn zut_sorted_utf8_names_returns_empty_for_empty_input() {
    assert_eq!(sorted_utf8_names([]), Vec::<String>::new());
}
