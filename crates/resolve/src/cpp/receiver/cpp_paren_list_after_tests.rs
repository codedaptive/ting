// codechi:test rit
//! `cpp_paren_list_after`: the list after a name, read over twelve lines of a file.

use super::cpp_paren_list_after::cpp_paren_list_after;
use ::resolve_base::context::MemoryContext;

#[test]
fn zut_cpp_paren_list_after() {
    let mut ctx = MemoryContext::default();
    let far = format!("call(\n{}a)", "\n".repeat(11));
    ctx.add_file("call.cpp", "int x;\nobj.call(a,\n  b);");
    ctx.add_file("far.cpp", &far);
    let mut failures = Vec::new();
    for (row, file, line, column, want) in [
        ("over two lines", "call.cpp", 2, 0, Some("a,\n  b")),
        ("from the column on", "call.cpp", 2, 4, Some("a,\n  b")),
        ("a column past the name", "call.cpp", 2, 5, None),
        ("its close past the twelfth line", "far.cpp", 1, 0, None),
        ("an unreadable file", "none.cpp", 1, 0, None),
    ] {
        let got = cpp_paren_list_after(file, line, column, "call", &ctx);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
