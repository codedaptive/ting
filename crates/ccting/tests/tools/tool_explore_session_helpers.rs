// codechi:test zut
//! Regression tests for the proof helpers in `tool_explore_session_read`, over literal answers and disk text. They fix the
//! renderer's line model: lines split on `\n`, so a file ending in a newline has an empty terminal line, which a recorded
//! range may name and an answer must show. Every recorded line, blank or terminal, must be exact in its own fence.
use std::panic::{catch_unwind, AssertUnwindSafe};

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

fn refusal(text: &str, ranges: &serde_json::Value, disk: &str) -> String {
    let payload = catch_unwind(AssertUnwindSafe(|| {
        assert_delivered_exactly(text, PATH, ranges, disk)
    }))
    .expect_err("the helper accepted a delivery it must refuse");
    match payload.downcast::<String>() {
        Ok(message) => *message,
        Err(payload) => payload
            .downcast::<&str>()
            .map(|m| m.to_string())
            .unwrap_or_default(),
    }
}

#[test]
fn the_helper_accepts_the_terminal_line_when_the_answer_emits_it() {
    assert_delivered_exactly(&answer("1\tA\n2\tB\n3\t"), PATH, &span(1, 3), "A\nB\n");
}

#[test]
fn the_helper_rejects_a_terminal_line_the_answer_omits() {
    let message = refusal(&answer("1\tA\n2\tB"), &span(1, 3), "A\nB\n");
    assert!(
        message.contains("src/x.ts:3 is recorded but its exact bytes are not in its own section"),
        "{message}"
    );
}

#[test]
fn the_helper_rejects_a_line_past_the_end_of_the_split() {
    let message = refusal(&answer("1\tA\n2\tB\n3\t"), &span(1, 4), "A\nB\n");
    assert!(
        message.contains("src/x.ts records line 4, past the 3 lines the file splits into"),
        "{message}"
    );
}

#[test]
fn the_helper_requires_a_blank_middle_line_too() {
    let message = refusal(&answer("1\tA\n3\tB"), &span(1, 3), "A\n\nB");
    assert!(
        message.contains("src/x.ts:2 is recorded but its exact bytes are not in its own section"),
        "{message}"
    );
}

#[test]
fn the_helper_keeps_carriage_returns_byte_exact_when_they_are_shown() {
    assert_delivered_exactly(&answer("1\tA\r\n2\tB\r\n3\t"), PATH, &span(1, 3), "A\r\nB\r\n");
}

#[test]
fn the_helper_rejects_a_line_whose_carriage_return_is_dropped() {
    let message = refusal(&answer("1\tA\n2\tB\n3\t"), &span(1, 3), "A\r\nB\r\n");
    assert!(
        message.contains("src/x.ts:1 is recorded but its exact bytes are not in its own section"),
        "{message}"
    );
}
