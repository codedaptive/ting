// codechi:test rit
use std::sync::Arc;

use super::stripped_function::stripped_function;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 name-matcher.ts:13948-13975: the function's lines joined with '\n', comments blanked to spaces of the same
// length, and each line's end offset in that text.

fn lines(source: &str) -> Arc<[String]> {
    source.split('\n').map(str::to_string).collect()
}

#[test]
fn stripped_function_blanks_comments_and_ends_each_line() {
    let first = lines("a\nfunction f() { // c\n  x;\n}\nz");
    let changed = lines("a\nfunction g() { /* d */\n  y;\n}\nz");
    // (lines, start, end, code, line ends): the function's lines; one running past the file stops at its last; a
    // repeat with the same allocation answers the same; changed lines at the same path, start and end answer their
    // own text.
    let rows: [(&Arc<[String]>, u32, u32, &str, &[usize]); 5] = [
        (&first, 2, 4, "function f() {     \n  x;\n}", &[19, 24, 26]),
        (&first, 2, 9, "function f() {     \n  x;\n}\nz", &[19, 24, 26, 28]),
        (&first, 2, 4, "function f() {     \n  x;\n}", &[19, 24, 26]),
        (&changed, 2, 4, "function g() {        \n  y;\n}", &[22, 27, 29]),
        (&first, 3, 3, "  x;", &[4]),
    ];
    for (row, (all, start, end, code, line_ends)) in rows.into_iter().enumerate() {
        let mut func = node("f", NodeKind::Function, "f", "f", "src/app.js", Language::Javascript, start);
        func.end_line = end;
        let function = stripped_function(&func, all, "src/app.js");
        assert_eq!((function.code.as_str(), function.line_ends.as_slice()), (code, line_ends), "row {row}");
    }
}
