//! Whether an edge line's marks have rule 49's text form.
use crate::scorecard::strip_marks;
use crate::uncertain_mark::UNCERTAIN_MARK;

/// None when `line` carries no mark, or ends with ` [name only]`, ` [low confidence <n>]` (n a number) or both in
/// that order (SPEC-ting-server rule 49); else why not. The entry mark `[reached only through uncertain edges]`
/// belongs on impact and affected entries, never on an edge line.
pub fn mark_form_failure(line: &str) -> Option<String> {
    if line.contains(UNCERTAIN_MARK) {
        return Some("an edge line carries the entry mark `[reached only through uncertain edges]`".into());
    }
    let (rest, confidence, name_only) = strip_marks(line);
    if rest.contains("[name only") || rest.contains("[low confidence") {
        return Some("a mark that is neither `[name only]` nor `[low confidence <n>]` with a number".into());
    }
    let Some(mut marks) = line.strip_prefix(rest.as_str()) else {
        return Some("the marks do not end the line".into());
    };
    if name_only {
        let Some(after) = marks.strip_prefix(" [name only]") else {
            return Some("`[name only]` is not the first mark, after one space".into());
        };
        marks = after;
    }
    if confidence.is_some() {
        let score = marks.strip_prefix(" [low confidence ").and_then(|m| m.strip_suffix(']'));
        if !score.is_some_and(|n| n.parse::<f64>().is_ok()) {
            return Some("the marks are not `[name only]` then one `[low confidence <n>]`, one space apart".into());
        }
        marks = "";
    }
    (!marks.is_empty()).then(|| "the marks do not end the line".into())
}
