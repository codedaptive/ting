// codechi:test rit
use super::writes_class_before::writes_class_before;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, NodeKind};

/// Whether a `class` is written between the member starting at `member` (line, UTF-16 column) and the `super.run`
/// call at `call` (line, UTF-16 column) in `source`.
fn writes(source: &str, member: (u32, u32), call: (u32, u32)) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("m.ts", source);
    let mut m = node("M::make", NodeKind::Method, "make", "M::make", "m.ts", Language::Typescript, member.0);
    m.start_column = member.1;
    let mut r = uref("M::make", "run", EdgeKind::Calls.into(), "m.ts", Language::Typescript, call.0);
    r.column = call.1;
    writes_class_before(&m, &r, &ctx)
}

#[test]
fn zut_class_expression_before_the_call() {
    assert!(writes("  make() { return class extends Other { run() { super.run(); } }; }", (1, 2), (1, 48)));
}

#[test]
fn zut_plain_method_writes_no_class() {
    assert!(!writes("  make() { return super.run(); }", (1, 2), (1, 18)));
}

#[test]
fn zut_class_in_a_comment_or_string_does_not_count() {
    assert!(!writes("  make() { /* class */ const s = 'class'; super.run(); }", (1, 2), (1, 42)));
}

#[test]
fn zut_member_named_class_does_not_count() {
    assert!(!writes("  make() { this.class; super.run(); }", (1, 2), (1, 23)));
}

#[test]
fn zut_class_after_the_call_does_not_count() {
    assert!(!writes("  make() { super.run(); return class {}; }", (1, 2), (1, 11)));
}

#[test]
fn zut_class_on_an_earlier_line_counts() {
    assert!(writes("  make() {\n    return class extends Other {\n      run() { super.run(); }\n    };\n  }", (1, 2), (3, 14)));
}

#[test]
fn zut_text_before_the_member_does_not_count() {
    assert!(!writes("class M { make() { super.run(); } }", (1, 10), (1, 19)));
}

// Columns are UTF-16 units: `é` is one unit, two bytes; `😀` two units, four bytes.
#[test]
fn zut_utf16_columns() {
    assert!(writes("  make() { const s = 'é😀'; return class extends O { r() { super.run(); } }; }", (1, 2), (1, 59)));
    assert!(!writes("  make() { const s = 'é😀'; super.run(); class X {} }", (1, 2), (1, 28)));
}

// Read as bytes, column 30 would start 16 bytes early, before `class K`.
#[test]
fn zut_member_column_is_utf16() {
    assert!(!writes("'éééééééééééééééé'; class K{} make() { super.run(); }", (1, 30), (1, 39)));
}

#[test]
fn zut_member_starting_after_the_call() {
    assert!(!writes("super.run();\nclass M {}\n", (2, 0), (1, 0)));
}
