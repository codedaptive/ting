// codechi:test zit
use super::*;
use crate::explore::source::prove_emitted_ranges;
use crate::explore::source::SourceView;
#[test]
fn numbered_and_plain_signatures_use_js_trim_without_claiming_transformed_disk_bytes() {
    let view = SourceView::new("\u{feff}  named() {\r\n  \r", true);
    let part = adaptive_signature(&view, 1, true).unwrap();
    assert_eq!(part.text, "1\tnamed() {");
    assert!(prove_emitted_ranges(&view, &[part]).is_empty());
    assert_eq!(
        adaptive_signature(&view, 1, false).unwrap().text,
        "named() {"
    );
    assert!(adaptive_signature(&view, 2, true).is_none());
    assert!(adaptive_signature(&view, 3, true).is_none());
}
