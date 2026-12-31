// codechi:test zut
use super::jsx_tags::jsx_tags;

#[test]
fn a_generic_tag_leaves_its_type_argument_to_open_the_next_match() {
    // 4fdda779 callback-synthesizer.ts:67-71: `<PaginatedList<Document>` matches both names.
    assert_eq!(
        jsx_tags("<PaginatedList<Document> items={x} />"),
        vec![(0, "PaginatedList"), (14, "Document")]
    );
}

#[test]
fn a_name_ends_only_at_space_slash_or_angle() {
    // 4fdda779 callback-synthesizer.ts:71: the lookahead `[\s/><]`.
    assert_eq!(jsx_tags("<div/><Card/>"), vec![(6, "Card")]);
    assert_eq!(jsx_tags("<Foo.Bar /> <Card\n/>"), vec![(12, "Card")]);
    assert_eq!(jsx_tags("x <Card"), vec![]);
    assert_eq!(jsx_tags("<card /> <_Card />"), vec![]);
}
