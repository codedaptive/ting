//! A file's lines.

use resolve_base_model::context::file_lines;
use resolve_base_model::context::MemoryContext;

#[test]
fn lines_split_at_lf_or_crlf_and_a_missing_file_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.rs", "one\r\ntwo\nthree");
    let lines: std::sync::Arc<[String]> = file_lines(&ctx, "a.rs").unwrap();
    assert_eq!(&*lines, &["one", "two", "three"]);
    assert!(file_lines(&ctx, "b.rs").is_none());
}
