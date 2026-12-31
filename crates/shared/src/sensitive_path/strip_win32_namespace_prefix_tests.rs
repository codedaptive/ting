// codechi:test zut

#[cfg(windows)]
use std::ffi::OsString;
#[cfg(windows)]
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use super::strip_win32_namespace_prefix;

#[test]
fn strip_win32_namespace_prefix_uses_standard_spelling() {
    for (input, expected) in [
        (r"\\?\C:\x", r"C:\x"),
        (r"\\?\UNC\host\share\x", r"\\host\share\x"),
        (r"\\?\Volume{abc}\x", r"\\?\Volume{abc}\x"),
        (r"C:\x", r"C:\x"),
    ] {
        assert_eq!(strip_win32_namespace_prefix(Path::new(input)), PathBuf::from(expected), "{input}");
    }
}

#[cfg(windows)]
#[test]
fn a_lone_surrogate_survives_the_strip() {
    let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    let input = [wide(r"\\?\C:\x"), vec![0xD800], wide("y")].concat();
    let expected = [wide(r"C:\x"), vec![0xD800], wide("y")].concat();
    let got = strip_win32_namespace_prefix(&PathBuf::from(OsString::from_wide(&input)));
    assert_eq!(got.as_os_str().encode_wide().collect::<Vec<u16>>(), expected);
}
