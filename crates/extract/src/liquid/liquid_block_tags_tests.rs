// codechi:test zit
use super::{liquid_block_tags, TagOccurrence};

fn tags(body: &str) -> Vec<TagOccurrence> {
    let view = format!("{{% liquid{body}%}}");
    liquid_block_tags(view.as_bytes(), 9, 9 + body.len(), "render|include", r#"['"]([^'"]+)['"]"#)
}

#[test]
fn each_line_starting_with_the_tag_is_one_occurrence_after_its_indent() {
    let got = tags("\n  render 'a'\n\tinclude \"b\"\n");
    assert_eq!(got.len(), 2);
    assert_eq!(got[0], TagOccurrence { index: 12, len: 10, groups: vec![Some((12, 18)), Some((20, 21))], text_end: 22 });
    assert_eq!((got[1].index, got[1].len, got[1].text_end), (24, 11, 35));
}

#[test]
fn prose_and_inline_comments_do_not_match() {
    assert!(tags("\n  echo 'render a'\n  # render 'a'\n  x render 'a'\n").is_empty());
}

#[test]
fn comment_and_raw_blocks_are_skipped_through_their_end_line() {
    let got = tags("\n  comment\n  render 'a'\n  endcomment\n  raw render 'x'\n  render 'y'\n  endraw\n  render 'b'\n");
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].groups[1], Some((95, 96)));
}
