// codechi:test rit
//! `cpp_code_lines`: comments are blanked, code is kept, and every line keeps its number.

use super::cpp_code_lines::cpp_code_lines;
use ::resolve_base::context::MemoryContext;

#[test]
fn zut_cpp_code_lines() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.cpp", "Table t; // Widget w;\n/* Gadget g;\n   more */\nint x;");
    let lines = cpp_code_lines("a.cpp", &ctx).unwrap_or_default();
    let mut failures = Vec::new();
    if lines.len() != 4 {
        failures.push(format!("line count: got {}, want 4", lines.len()));
    }
    for (row, at, kept, gone) in [
        ("code before a line comment", 0, "Table t;", "Widget"),
        ("a block comment's first line", 1, "", "Gadget"),
        ("a block comment's last line", 2, "", "more"),
        ("plain code", 3, "int x;", "//"),
    ] {
        let line = lines.get(at).map(String::as_str).unwrap_or_default();
        if !line.contains(kept) || line.contains(gone) {
            failures.push(format!("{row}: got {line:?}"));
        }
    }
    if cpp_code_lines("missing.cpp", &ctx).is_some() {
        failures.push("an unreadable file: want None".to_owned());
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
