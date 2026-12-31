// codechi:test rit
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use ::resolve_base::context::MemoryContext;

#[test]
fn split_at_either_line_end_and_none_for_a_missing_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.swift", "a\r\nb\nc");
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    assert_eq!(
        t.lines_of("A.swift").as_deref().map(Vec::as_slice),
        Some(["a".to_string(), "b".into(), "c".into()].as_slice())
    );
    assert!(t.lines_of("B.swift").is_none());
}
