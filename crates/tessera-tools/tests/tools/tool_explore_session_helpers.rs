//! Regression tests for the proof helpers in `tool_explore_session_read`, over literal answers and disk text. They fix the
//! renderer's line model: lines split on `\n`, so a file ending in a newline has an empty terminal line, which a recorded
//! range may name and an answer must show. Every recorded line, blank or terminal, must be exact in its own fence.
use serde_json::json;

use super::tool_explore_session_read::assert_delivered_exactly;

const PATH: &str = "src/x.ts";

/// An answer whose section for `PATH` holds `body` between a typescript fence and its close.
fn answer(body: &str) -> String {
    format!("**`{PATH}`** (f)\n```typescript\n{body}\n```")
}

fn span(start: u64, end: u64) -> serde_json::Value {
    json!([{"start": start, "end": end}])
}

fn delivery(body: &str, end: u64, disk: &str, expected: Option<&str>) {
    let check = || assert_delivered_exactly(&answer(body), PATH, &span(1, end), disk);
    if let Some(expected) = expected {
        let error = std::panic::catch_unwind(check).expect_err("invalid delivery was accepted");
        let message = error.downcast_ref::<String>().map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied()).unwrap();
        assert!(message.contains(expected), "expected {expected:?}, got {message:?}");
    } else {
        check();
    }
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    rows!(cases, delivery;
        the_helper_accepts_the_terminal_line_when_the_answer_emits_it: ("1\tA\n2\tB\n3\t", 3, "A\nB\n", None),
        the_helper_rejects_a_terminal_line_the_answer_omits: ("1\tA\n2\tB", 3, "A\nB\n", Some("src/x.ts:3 is recorded but its exact bytes are not in its own section")),
        the_helper_rejects_a_line_past_the_end_of_the_split: ("1\tA\n2\tB\n3\t", 4, "A\nB\n", Some("src/x.ts records line 4, past the 3 lines the file splits into")),
        the_helper_requires_a_blank_middle_line_too: ("1\tA\n3\tB", 3, "A\n\nB", Some("src/x.ts:2 is recorded but its exact bytes are not in its own section")),
        the_helper_keeps_carriage_returns_byte_exact_when_they_are_shown: ("1\tA\r\n2\tB\r\n3\t", 3, "A\r\nB\r\n", None),
        the_helper_rejects_a_line_whose_carriage_return_is_dropped: ("1\tA\n2\tB\n3\t", 3, "A\r\nB\r\n", Some("src/x.ts:1 is recorded but its exact bytes are not in its own section")),
    );
}
