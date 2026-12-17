// codechi:test zit
use super::edge_marks::EdgeMarks;
use super::edge_marks_text::edge_marks_text;

#[test]
fn marks_print_in_order() {
    let marks = |name_only, low_confidence, confidence| EdgeMarks {
        name_only,
        low_confidence,
        confidence,
    };
    let cases = [
        (marks(false, false, 1.0), ""),
        (marks(true, false, 1.0), "[name only]"),
        (marks(false, true, 0.7), "[low confidence 0.7]"),
        (marks(true, true, 0.5), "[name only] [low confidence 0.5]"),
    ];
    for (marks, expected) in cases {
        assert_eq!(edge_marks_text(&marks), expected, "{marks:?}");
    }
}
