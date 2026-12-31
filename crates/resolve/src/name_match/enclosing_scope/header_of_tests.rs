// codechi:test rit
use super::header_of::header_of;
use ::resolve_base::{context::MemoryContext, test_support::node};
use ::shared::{Language, NodeKind};

fn header(source: &str, line: u32) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("A.java", source);
    header_of(&node("a", NodeKind::Class, "A", "A", "A.java", Language::Java, line), &ctx)
}

// Fork name-matcher.ts:14445-14454.
#[test]
fn zut_header_stops_at_the_brace() {
    assert_eq!(header("package p;\nclass A extends B {\n}\n", 2), Some(" class A extends B ".into()));
}

#[test]
fn zut_header_spans_lines() {
    assert_eq!(
        header("class A\n  extends B\n  implements C {\n}", 1),
        Some(" class A   extends B   implements C ".into())
    );
}

#[test]
fn zut_header_reads_at_most_31_lines() {
    let source = format!("class A\n{}", "x\n".repeat(40));
    assert_eq!(header(&source, 1), Some(format!(" class A{}", " x".repeat(30))));
}

#[test]
fn zut_unreadable_file_has_no_header() {
    let ctx = MemoryContext::default();
    assert_eq!(header_of(&node("a", NodeKind::Class, "A", "A", "gone.java", Language::Java, 1), &ctx), None);
}
