//! Which of the four core answers (ADR 0029) an answer is.
use crate::answer_key::AnswerKey;

/// `definition`, `callers`, `callees` or `reach` for an answer of a core tool, else None. node's file-lines
/// answers (a query id holding `-lines`) are source text, not where a name is defined, so they are not core;
/// explore and context are not core either (ADR 0029). A `.fresh` or `.checkpoint` id is the same answer.
pub fn core_tool(key: &AnswerKey) -> Option<&'static str> {
    match key.tool.as_str() {
        "node" if key.query.contains("-lines") => None,
        "node" | "search" => Some("definition"),
        "callers" => Some("callers"),
        "callees" => Some("callees"),
        "impact" | "blast" => Some("reach"),
        _ => None,
    }
}
