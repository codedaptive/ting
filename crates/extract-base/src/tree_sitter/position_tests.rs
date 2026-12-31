// codechi:test zut
use super::test_support::*;

#[test]
fn crlf_and_bmp_and_astral_characters_keep_native_lines_and_utf16_columns() {
    let result = run(
        "// é😀\r\nconst X: &str = \"é😀\"; fn go() {}\r\n",
        &Config::default(),
    );
    let go = named(&result, "go");
    assert_eq!((go.start_line, go.start_column, go.end_column), (2, 23, 33));
}
