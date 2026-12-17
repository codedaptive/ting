// codechi:test zit
use super::{capture_name_end, TagOccurrence};

fn name_end(text: &str, len: usize, group: usize, name: (usize, usize)) -> Option<usize> {
    let mut groups = vec![Some((0, 7)), None, None, None];
    groups[group] = Some(name);
    capture_name_end(text.as_bytes(), &TagOccurrence { index: 0, len, groups, text_end: text.len() })
}

#[test]
fn a_bare_name_leaves_only_the_final_trim_marker_out() {
    assert_eq!(name_end("capture a-%}", 10, 3, (8, 10)), Some(9));
    assert_eq!(name_end("capture a--%}", 11, 3, (8, 11)), Some(10));
    assert_eq!(name_end("capture title-text-%}", 19, 3, (8, 19)), Some(18));
    let view = b"  {% capture a-%}";
    let occurrence = TagOccurrence {
        index: 2,
        len: 13,
        groups: vec![Some((5, 12)), None, None, Some((13, 15))],
        text_end: view.len(),
    };
    assert_eq!(capture_name_end(view, &occurrence), Some(14));
}

#[test]
fn a_name_ends_at_space_a_close_or_the_end_of_its_text() {
    for text in ["capture a %}", "capture a\t", "capture a\r", "capture a%}", "capture a"] {
        assert_eq!(name_end(text, 9, 3, (8, 9)), Some(9), "{text:?}");
    }
    assert_eq!(name_end("capture a-", 10, 3, (8, 10)), Some(10));
    assert_eq!(name_end("capture a- %}", 10, 3, (8, 10)), Some(10));
}

#[test]
fn quoted_names_end_inside_the_quotes_without_losing_hyphens() {
    assert_eq!(name_end("capture 'a' %}", 11, 1, (9, 10)), Some(10));
    assert_eq!(name_end("capture \"a\"-%}", 11, 2, (9, 10)), Some(10));
    assert_eq!(name_end("capture 'a-'%}", 12, 1, (9, 11)), Some(11));
    assert_eq!(name_end("capture \"a-\"", 12, 2, (9, 11)), Some(11));
}

#[test]
fn a_name_going_on_with_anything_else_does_not_match() {
    assert_eq!(name_end("capture a.name %}", 9, 3, (8, 9)), None);
    assert_eq!(name_end("capture 'a'b %}", 11, 1, (9, 10)), None);
    assert_eq!(name_end("capture a-}", 10, 3, (8, 10)), None);
}

#[test]
fn the_end_is_the_end_of_the_text_matched_in_not_of_the_view() {
    let view = b"capture a|rest";
    let mut occurrence = TagOccurrence {
        index: 0,
        len: 9,
        groups: vec![Some((0, 7)), None, None, Some((8, 9))],
        text_end: 9,
    };
    assert_eq!(capture_name_end(view, &occurrence), Some(9));
    occurrence.text_end = view.len();
    assert_eq!(capture_name_end(view, &occurrence), None);
}
