// codechi:test rit
//! `cpp_member_operator`: `.` or `->` after the receiver, on its line or the next three (fork name-matcher.ts:18145-18153).

use super::cpp_member_operator::cpp_member_operator;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

#[test]
fn zut_cpp_member_operator_reads_the_written_operator() {
    let mut failures = Vec::new();
    for (row, source, line, column, receiver, expected) in [
        ("dot", "  obj.run();", 1, 2, "obj", Some(".")),
        ("arrow", "  ptr->run();", 1, 2, "ptr", Some("->")),
        ("space before dot", "  obj .run();", 1, 2, "obj", Some(".")),
        ("second line", "x;\n  it->next();", 2, 2, "it", Some("->")),
        ("no operator", "  obj(run);", 1, 2, "obj", None),
        ("scope operator", "  obj::run();", 1, 2, "obj", None),
        ("another receiver", "  other.run();", 1, 2, "obj", None),
        ("column off the receiver", "  obj.run();", 1, 0, "obj", None),
        ("operator on the next line", "  table_\n      .insert(x);", 1, 2, "table_", Some(".")),
        ("operator three lines on", "  table_\n\n\n  ->insert();", 1, 2, "table_", Some("->")),
        ("operator four lines on", "  table_\n\n\n\n  .insert();", 1, 2, "table_", None),
        ("column past the line", "  obj.run();", 1, 40, "obj", None),
        ("line past the file", "  obj.run();", 3, 2, "obj", None),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_file("a.cpp", source);
        let mut r = uref("caller", "run", EdgeKind::Calls.into(), "a.cpp", Language::Cpp, line);
        r.column = column;
        let actual = cpp_member_operator(receiver, &r, &ctx);
        if actual != expected {
            failures.push((row, expected, actual));
        }
    }
    assert!(failures.is_empty(), "failed rows (row, expected, actual): {failures:?}");
}
