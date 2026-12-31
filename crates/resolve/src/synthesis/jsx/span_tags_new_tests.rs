// codechi:test zit
use super::span_tags::SpanTags;

#[test]
fn tags_in_first_order_with_their_first_opening_line() {
    // 4fdda779 callback-synthesizer.ts:2307-2320: `<List<Item>` names `Item` only as a type argument (line 0), and
    // `Card` is written bare in `const Card`.
    let src = "function A() {\n  const Card = 1;\n  return <><Card/><List<Item>/></>;\n}";
    let names = SpanTags::new(src.to_string(), 10);
    let tags: Vec<(&str, u32)> = names.tags.iter().map(|(name, line)| (name.as_str(), *line)).collect();
    assert_eq!(tags, [("Card", 12), ("List", 12), ("Item", 0)]);
    assert_eq!(names.bare.iter().collect::<Vec<_>>(), ["Card"]);
}

#[test]
fn a_type_argument_first_takes_the_line_of_a_later_tag() {
    // 4fdda779 callback-synthesizer.ts:2318: `if (!names.tags.get(name))` sets the line while it is 0.
    let names = SpanTags::new("a<Card>();\nreturn <Card/>;".to_string(), 1);
    assert_eq!(names.tags, [("Card".to_string(), 2)]);
}

#[test]
fn a_span_without_markup_holds_no_tags() {
    // 4fdda779 callback-synthesizer.ts:2310: `src.includes('</') || src.includes('/>')`.
    let names = SpanTags::new("const x = <Card>;".to_string(), 1);
    assert!(names.tags.is_empty());
    assert!(names.bare.is_empty());
}
