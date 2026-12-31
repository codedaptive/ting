// codechi:test zit
use super::span_tags::SpanTags;

#[test]
fn a_name_is_destructured_only_from_its_line_on() {
    // 4fdda779 callback-synthesizer.ts:2345-2351: through the `index`th line (`lineEnd`).
    let names = SpanTags::new("function A() {\n  const { Card } = x;\n  return <Card/>;\n}".to_string(), 1);
    assert!(!names.destructured_by("Card", 0));
    assert!(names.destructured_by("Card", 1));
    assert!(names.destructured_by("Card", 2));
}

#[test]
fn each_line_and_name_is_read_once() {
    // 4fdda779 callback-synthesizer.ts:2347-2349: the answer is kept under (index, name).
    let names = SpanTags::new("const { Card } = x;".to_string(), 1);
    assert!(names.destructured_by("Card", 0));
    assert!(names.destructured_by("Card", 0));
    assert!(!names.destructured_by("List", 0));
    assert_eq!(names.destructured.borrow().len(), 2);
}
