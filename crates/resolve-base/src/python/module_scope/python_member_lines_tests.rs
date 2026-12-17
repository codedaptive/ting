// codechi:test zit
use super::python_member_lines;
use crate::context::MemoryContext;

// Fork name-matcher.ts:523-530: comments are blanked without losing line positions.
#[test]
fn zut_member_lines_preserves_lines_after_comment() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "x = 1 # comment\ny = 2");
    let lines = python_member_lines("a.py", &ctx);
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("x = 1 "));
    assert!(!lines[0].contains("comment"));
    assert_eq!(lines[1], "y = 2");
}
