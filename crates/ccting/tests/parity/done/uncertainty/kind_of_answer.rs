//! Which shape an answer of forms.tsv has, from its id and its text.
use serde_json::Value;

use super::AnswerKind;
use crate::answer_json::answer_json;

/// The kind of the answer `id` (`<tool>/<name>`, as forms.tsv names it) whose raw text is `text`: the tool part
/// names the command, and an impact or affected answer whose stdout is a JSON object is its JSON form. None for a
/// tool part forms.tsv does not use.
pub fn kind_of_answer(id: &str, text: &str) -> Option<AnswerKind> {
    let (tool, _) = id.split_once('/')?;
    let json = || matches!(answer_json(text), Some(Value::Object(_)));
    Some(match tool {
        "explore" | "cli-explore" => AnswerKind::ExploreText,
        "impact" | "cli-impact" if json() => AnswerKind::ImpactJson,
        "impact" => AnswerKind::ImpactMcpText,
        "cli-impact" => AnswerKind::ImpactCliText,
        "affected" if json() => AnswerKind::AffectedJson,
        "affected" => AnswerKind::AffectedText,
        "suspects" => AnswerKind::Suspects,
        "help" => AnswerKind::Help,
        _ => return None,
    })
}
