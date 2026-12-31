// codechi:test zut
//! `directive_lines`.

use super::directive_lines::directive_lines;

fn lines(source: &str, expected: &[&str]) {
    assert_eq!(directive_lines(source), expected);
}

macro_rules! cases {
    ($($name:ident: ($source:expr, $expected:expr)),* $(,)?) => {
        $(#[test] fn $name() { lines($source, $expected); })*
    };
}

cases! {
    u2_contract_block_comment: ("/*\n#define N 1\n*/", &["/*", "", "*/"]),
    u2_contract_trailing_line_comment: ("#define N x // c", &["#define N x "]),
    u2_contract_inline_block_comment: ("#define N /* c */ x", &["#define N   x"]),
    u2_contract_non_directive_verbatim: ("int n; /* c */ // d", &["int n; /* c */ // d"]),
    u2_contract_quoted_line_comment: ("#define URL \"https://example.test/a\"", &["#define URL \"https://example.test/a\""]),
    u2_contract_crlf: ("#define N 1\r\nint n;\r\n", &["#define N 1", "int n;", ""]),
    u2_contract_lf: ("#define N 1\nint n;\n", &["#define N 1", "int n;", ""]),
    raw_block_marker_before_define: (
        "const char *s = R\"(/*)\";\n#define N 1",
        &["const char *s = \0\0\0\0\0\0\0;", "#define N 1"]
    ),
    raw_quote_and_block_marker_before_if: (
        "R\"(\n\"hello\" /*\n)\"\n#if 1 // c",
        &["\0\0\0", "\0\0\0\0\0\0\0\0\0\0", "\0\0", "#if 1 "]
    ),
    raw_body_directive_is_masked: (
        "R\"(\n#define X 1\n)\"",
        &["\0\0\0", "\0\0\0\0\0\0\0\0\0\0\0", "\0\0"]
    ),
}
