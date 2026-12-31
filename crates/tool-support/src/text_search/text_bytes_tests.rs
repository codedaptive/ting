// codechi:test zut
use super::text_bytes::text_bytes;

#[test]
fn zut_text_bytes_is_the_text_ripgrep_searches() {
    // (label, file bytes, the text ripgrep 15.2.0 reports for them with -a)
    let rows: [(&str, &[u8], &[u8]); 11] = [
        ("utf8 bom", b"\xef\xbb\xbfneedle\n", b"needle\n"),
        (
            "utf8 bom twice",
            b"\xef\xbb\xbf\xef\xbb\xbfneedle\n",
            b"\xef\xbb\xbfneedle\n",
        ),
        ("utf16le", b"\xff\xfen\0e\0e\0d\0l\0e\0\n\0", b"needle\n"),
        ("utf16be", b"\xfe\xff\0n\0e\0e\0d\0l\0e\0\n", b"needle\n"),
        (
            "odd trailing byte",
            b"\xff\xfen\0e\0e\0d\0l\0e\0\n\0x",
            "needle\n\u{fffd}".as_bytes(),
        ),
        (
            "odd byte after high surrogate",
            b"\xff\xfea\0\x3d\xd8x",
            "a\u{fffd}".as_bytes(),
        ),
        (
            "unpaired high surrogate",
            b"\xff\xfea\0\x3d\xd8b\0",
            "a\u{fffd}b".as_bytes(),
        ),
        (
            "unpaired low surrogate",
            b"\xff\xfea\0\0\xdcb\0",
            "a\u{fffd}b".as_bytes(),
        ),
        ("utf16 bom only", b"\xff\xfe", b""),
        (
            "invalid utf8 unchanged",
            b"x\xff\xfe needle\n",
            b"x\xff\xfe needle\n",
        ),
        ("empty", b"", b""),
    ];
    let failures: Vec<_> = rows
        .iter()
        .filter(|(_, raw, text)| text_bytes(raw).as_ref() != *text)
        .map(|(label, raw, text)| format!("{label}: got {:?}, expected {text:?}", text_bytes(raw)))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
