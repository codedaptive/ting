// codechi:test zut
use super::include_refids;

fn refids(body: &str) -> Vec<(usize, String)> {
    include_refids(&body.encode_utf16().collect::<Vec<u16>>())
}

#[test]
fn each_include_in_order_with_its_offset() {
    let body = "SELECT <include refid=\"cols\"/> FROM t <include refid='more'/>";
    assert_eq!(refids(body), vec![(7, "cols".to_string()), (38, "more".to_string())]);
}

#[test]
fn the_last_refid_of_one_tag_counts() {
    assert_eq!(refids("<include refid=\"a\" refid=\"b\"/>"), vec![(0, "b".to_string())]);
}

#[test]
fn other_attributes_and_tags_are_not_includes() {
    assert!(refids("<include id=\"a\"/><includes refid=\"b\"/><include xrefid=\"c\"/>").is_empty());
}

#[test]
fn offsets_are_utf16_units() {
    assert_eq!(refids("\u{1F600}<include refid=\"c\"/>"), vec![(2, "c".to_string())]);
}
