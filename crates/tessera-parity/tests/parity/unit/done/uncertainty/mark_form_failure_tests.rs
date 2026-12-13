use crate::done::uncertainty::mark_form_failure;

/// Rule 49's text form: `[name only]`, `[low confidence <n>]`, or both in that order, ending the edge's line.
fn zut_mark_form_failure() {
    for (case, line, fails) in [
        ("no mark", "- a → b", false),
        ("name only", "- a → b [name only]", false),
        ("low confidence", "- a → b [low confidence 0.7]", false),
        ("both in order", "- a → b [name only] [low confidence 0.65]", false),
        ("a flow arrow", "   ↓ calls (when x) [name only] [low confidence 0.4]", false),
        ("both out of order", "- a → b [low confidence 0.7] [name only]", true),
        ("a mark inside the line", "- a [name only] → b", true),
        ("no number", "- a → b [low confidence high]", true),
        ("no space before the mark", "- a → b[name only]", true),
        ("a mark twice", "- a → b [name only] [name only]", true),
        ("the entry mark on an edge", "- a → b [reached only through uncertain edges]", true),
    ] {
        assert_eq!(mark_form_failure(line).is_some(), fails, "{case}: {:?}", mark_form_failure(line));
    }
}

case_table! {
    zut_mark_form_failure,
}
