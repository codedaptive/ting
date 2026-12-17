// codechi:test rit
use super::ts_class_lines::ts_class_lines;
use super::ts_field_memo::TsFieldMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:30109-30115 slices the inclusive span and removes line and inline block comments.
#[test]
fn zut_class_span_and_line_comments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "before\nclass A { // tail\n  x: /* inline */ T;\n}\nafter\n");
    let mut cls = node("a", NodeKind::Class, "A", "A", "a.ts", Language::Typescript, 2);
    cls.end_line = 4;
    assert_eq!(*ts_class_lines(&cls, &ctx, &TsFieldMemo::default()), ["class A { ", "  x:  T;", "}"]);
}

// Fork name-matcher.ts:30097-30125 keeps 32: here by range, so two classes of one minified line share an entry.
#[test]
fn zut_class_lines_memo_by_range() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("min.js", "class A{} class B{x=new C()}");
    let memo = TsFieldMemo::default();
    let a = node("a", NodeKind::Class, "A", "A", "min.js", Language::Javascript, 1);
    let b = node("b", NodeKind::Class, "B", "B", "min.js", Language::Javascript, 1);
    assert_eq!(*ts_class_lines(&a, &ctx, &memo), ["class A{} class B{x=new C()}"]);
    assert_eq!(*ts_class_lines(&b, &ctx, &memo), ["class A{} class B{x=new C()}"]);
    assert_eq!(memo.class_lines.lock().unwrap().len(), 1);
    for line in 1..=40 {
        let mut cls = node("c", NodeKind::Class, "C", "C", "min.js", Language::Javascript, line);
        cls.end_line = line;
        ts_class_lines(&cls, &ctx, &memo);
    }
    assert_eq!(memo.class_lines.lock().unwrap().len(), 32);
}
