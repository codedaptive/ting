// codechi:test zut
use crate::FileSourceError::Io;
use super::revision_no_contents::revision_no_contents;

#[test]
fn names_the_path() {
    for (label, rel, expected) in [
        ("nested", &b"a/b"[..], "no stored contents for a/b"),
        ("not UTF-8", &b"a\xff"[..], "no stored contents for a\u{fffd}"),
    ] {
        assert_eq!(revision_no_contents(rel), Io(expected.into()), "{label}");
    }
}
