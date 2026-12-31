// codechi:test rit
use super::ts_declaration_head::ts_declaration_head;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

fn head(source: Option<&str>, start_line: u32) -> Option<String> {
    let mut ctx = MemoryContext::default();
    if let Some(source) = source {
        ctx.add_file("a.ts", source);
    }
    ts_declaration_head(&node("m", NodeKind::Method, "m", "A::m", "a.ts", Language::Typescript, start_line), &ctx)
}

// Fork name-matcher.ts:30404-30405,30732-30733: the declaration's line and the two after it, joined by a space.
#[test]
fn zut_three_lines_joined() {
    assert_eq!(head(Some("a\r\nb\nc\nd\ne\n"), 2).as_deref(), Some("b c d"));
}
// Fork :30733: fewer lines remain at the file's end.
#[test]
fn zut_head_at_file_end() {
    assert_eq!(head(Some("a\nb"), 2).as_deref(), Some("b"));
}
// Fork :30732: an unreadable file has no head.
#[test]
fn zut_unreadable_file_has_none() {
    assert_eq!(head(None, 1), None);
}
