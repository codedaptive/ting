//! `edge_marks_text`: an edge's marks as a text line shows them (SPEC rule 49).

use crate::EdgeMarks;
use shared_text::js_number_string;

/// `[name only]` and `[low confidence <n>]`, in that order and joined by one space, for the marks the edge carries;
/// empty when it carries neither. No leading space: the caller adds it.
pub fn edge_marks_text(marks: &EdgeMarks) -> String {
    let mut parts = Vec::new();
    if marks.name_only {
        parts.push("[name only]".to_string());
    }
    if marks.low_confidence {
        parts.push(format!("[low confidence {}]", js_number_string(marks.confidence)));
    }
    parts.join(" ")
}
