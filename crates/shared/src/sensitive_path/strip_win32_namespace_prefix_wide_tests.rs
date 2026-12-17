// codechi:test zut
//! Namespace prefixes come off drive and UNC paths only; every other unit is kept as spelled.

use super::strip_win32_namespace_prefix_wide::strip_win32_namespace_prefix_wide;

/// An unpaired high surrogate: not valid UTF-16, so a lossy round trip would turn it into U+FFFD.
const LONE: u16 = 0xD800;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

fn with_lone(head: &str, tail: &str) -> Vec<u16> {
    [wide(head), vec![LONE], wide(tail)].concat()
}

#[test]
fn drive_and_unc_namespace_paths_lose_their_prefix() {
    let rows = [
        (wide(r"\\?\C:\x"), wide(r"C:\x")),
        (wide("//./c:/x"), wide("c:/x")),
        (wide(r"\\?\UNC\host\share\x"), wide(r"\\host\share\x")),
        (wide(r"\\?\unc\host\s"), wide(r"\\host\s")),
        (wide(r"\\?\Volume{abc}\x"), wide(r"\\?\Volume{abc}\x")),
        (wide(r"\\.\PIPE\x"), wide(r"\\.\PIPE\x")),
        (wide(r"C:\x"), wide(r"C:\x")),
        (wide("/etc"), wide("/etc")),
        (wide(r"\\host\share"), wide(r"\\host\share")),
        (with_lone(r"\\?\C:\x", "y"), with_lone(r"C:\x", "y")),
        (with_lone(r"\\?\UNC\host\", "s"), with_lone(r"\\host\", "s")),
        (with_lone(r"\\?\Volume{abc}\", ""), with_lone(r"\\?\Volume{abc}\", "")),
        (with_lone(r"C:\", "x"), with_lone(r"C:\", "x")),
    ];
    for (input, expected) in rows {
        assert_eq!(strip_win32_namespace_prefix_wide(&input), expected, "input {input:?}");
    }
}
