// codechi:test zut
use super::top_level_items::top_level_items;

// 4fdda779 frameworks/react.ts:1489-1511.

#[test]
fn nested_brackets_and_strings_stay_whole() {
    assert_eq!(top_level_items("a, [b, c], 'd,e'"), vec!["a", "[b, c]", "'d,e'"]);
}

#[test]
fn hole_is_an_empty_entry() {
    assert_eq!(top_level_items(", second"), vec!["", "second"]);
}

#[test]
fn trailing_comma_adds_no_hole() {
    assert_eq!(top_level_items("a, b,"), vec!["a", "b"]);
}

#[test]
fn empty_text_has_no_entries() {
    assert_eq!(top_level_items("  "), Vec::<&str>::new());
}

#[test]
fn unclosed_string_ends_the_scan() {
    assert_eq!(top_level_items("a, 'b, c"), vec!["a", "'b, c"]);
}
