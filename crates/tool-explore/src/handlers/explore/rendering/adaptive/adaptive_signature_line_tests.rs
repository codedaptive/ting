// codechi:test zit
use super::super::explore_render_fixture_tests::sym;
use super::*;
use crate::explore::source::SourceView;
#[test]
fn every_allowed_name_offset_is_selected_but_the_fifth_line_falls_back_to_start() {
    for offset in 0..4 {
        let mut lines = vec!["  @decorator"; offset];
        lines.push("  named() {");
        let text = lines.join("\n");
        assert_eq!(
            adaptive_signature_line(&SourceView::new(&text, true), &sym("named", 1, 9)),
            u32::try_from(offset + 1).unwrap()
        );
    }
    assert_eq!(
        adaptive_signature_line(
            &SourceView::new("a\nb\nc\nd\nnamed", false),
            &sym("named", 1, 5)
        ),
        1
    );
}
