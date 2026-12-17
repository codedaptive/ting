// codechi:test rit
//! `ExactNameMemo::file` reads a file once and keeps its lines as `file_lines` splits them.

use super::exact_name_memo::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn keeps_the_text_and_its_lines_without_carriage_returns() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", "one\r\ntwo\n");
    let file = ExactNameMemo::default().file(&ctx, "a.js").expect("a readable file");
    assert_eq!(file.text, "one\r\ntwo\n");
    assert_eq!(file.lines, ["one", "two", ""]);
}

#[test]
fn answers_from_the_first_read_after_the_file_changes() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", "first\n");
    let memo = ExactNameMemo::default();
    assert_eq!(memo.file(&ctx, "a.js").map(|f| f.lines[0].clone()).as_deref(), Some("first"));
    ctx.add_file("a.js", "second\n");
    assert_eq!(memo.file(&ctx, "a.js").map(|f| f.lines[0].clone()).as_deref(), Some("first"));
}

#[test]
fn keeps_an_unreadable_file_as_none() {
    let mut ctx = MemoryContext::default();
    let memo = ExactNameMemo::default();
    assert!(memo.file(&ctx, "a.js").is_none());
    ctx.add_file("a.js", "late\n");
    assert!(memo.file(&ctx, "a.js").is_none());
}
