//! `parse_timeout_message`: the message of a parse that ran past its budget.

/// The fork's `parseTimeoutMessage` (`src/extraction/parse-budget.ts`): worded as the parse pool words its own
/// timeout, with the budget in milliseconds.
pub fn parse_timeout_message(budget_ms: u32) -> String {
    format!("Parse timed out after {budget_ms}ms")
}
