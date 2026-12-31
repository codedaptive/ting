//! One hand-checked correct answer (correct/<language>.tsv).
use crate::answer_key::AnswerKey;

/// A fact about a sample, checked by reading its source by hand, that a correct tool's answer must show: a symbol
/// that must exist, or a call that must resolve to a given definition. `answer` names the answer that must show
/// it: a JSON answer, or, when `under` is `mcp-text`, an MCP text answer whose symbols mcp_text_entries.rs reads as
/// objects with string fields `name`, `filePath` and `line`, and `kind` when the text shows one. In a JSON answer, some object, held under
/// the key `under` at any depth (as the key's value, or as an element of the array that is its value; `*` takes every
/// object anywhere), must carry every `fields` pair; in an MCP text answer, some entry must.
/// A pair's value is compared with the field's string, or with the text of its number or boolean.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorrectAnswer {
    pub id: String,
    pub answer: AnswerKey,
    pub under: String,
    pub fields: Vec<(String, String)>,
}
