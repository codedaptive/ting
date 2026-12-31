// codechi:test rit
use super::assemble_explore_text::assemble_explore_text;
use super::explore_test_fixture::section;
use super::rendering::FileSection;
use crate::explore::session::ExploreLineRange;

/// The shared fixture section, its header and body set to known text and no pointer.
fn plain_section() -> FileSection {
    let mut s = section();
    s.header = "H".into();
    s.body = "B".into();
    s.pointer = String::new();
    s
}

#[test]
fn a_section_is_its_header_a_blank_line_and_one_fence_and_the_text_ends_with_a_newline() {
    let text = assemble_explore_text(&["P".into()], &[plain_section()]);
    assert_eq!(text, "P\nH\n\n```typescript\nB\n```\n");
}

#[test]
fn a_pointer_follows_the_header_when_a_section_has_no_body() {
    let mut s = plain_section();
    s.body = String::new();
    s.pointer = "PTR".into();
    assert_eq!(assemble_explore_text(&["P".into()], &[s]), "P\nH\n\nPTR\n");
}

#[test]
fn a_section_sent_earlier_adds_its_note_to_the_source_header_line() {
    let mut s = plain_section();
    s.covered = vec![ExploreLineRange { start: 1, end: 1 }];
    let text = assemble_explore_text(&["> The code below is the verbatim source.".into()], &[s]);
    let first = text.lines().next().unwrap();
    assert!(first.starts_with("> The code below is the verbatim source. (Files marked **\"Already sent earlier in this conversation\"**"));
    assert!(first.ends_with("scroll back for it rather than re-fetching or Reading.)"));
}

#[test]
fn a_stale_omitted_section_adds_its_exception_to_the_source_header_line() {
    let mut s = plain_section();
    s.mode = "stale-omitted".into();
    let text = assemble_explore_text(&["> The code below is the verbatim source.".into()], &[s]);
    assert!(text.lines().next().unwrap().contains("(Exception: files flagged \"⚠ changed on disk\" below drifted from the index after their last sync"));
}
