// codechi:test zut
use super::code_name_spans;

macro_rules! rows {
    ($(($test:ident, $source:expr, $language:expr, $lines:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $test() { assert_eq!(code_name_spans($source, $language, $lines, "name"), $expected); })+
    };
}

rows!(
    (zut_code_name_spans_rust_comment_and_string,
        "fn f() {\n    // name\n    let s = \"name\";\n    name(); name2(); x.name;\n}\n", "rust", (1, 5),
        vec![(4, 4, 8), (4, 23, 27)]),
    (zut_code_name_spans_python_comment_and_string,
        "def f():\n    # name\n    s = 'name'\n    name()\n", "python", (1, 4), vec![(4, 4, 8)]),
    (zut_code_name_spans_lines_bound, "name\nname\nname\n", "python", (2, 2), vec![(2, 0, 4)]),
    (zut_code_name_spans_utf16_columns, "let é = name;\n", "rust", (1, 1), vec![(1, 8, 12)]),
    (zut_code_name_spans_unknown_language_strings, "x = \"name\" + name\n", "cobol", (1, 1), vec![(1, 13, 17)]),
);
