//! Rule 49 on an affected JSON answer: its `uncertainTests`.
use super::{answer_owner, AnswerKind};
use crate::answer_json::answer_json;
use crate::done::{RuleOutcome, RuleVerdict};

/// One rule 49 verdict on the affected JSON answer `id` (SPEC-ting-server rule 49): `affectedTests` is an array
/// of paths, and `uncertainTests` is left out or is a non-empty array of paths each listed in `affectedTests`.
pub fn judge_affected_json(id: &str, text: &str) -> RuleVerdict {
    let json = answer_json(text);
    let paths = |key: &str| -> Option<Option<Vec<String>>> {
        let Some(value) = json.as_ref()?.get(key) else { return Some(None) };
        let items = value.as_array()?.iter().map(|item| item.as_str().map(str::to_string));
        items.collect::<Option<Vec<_>>>().map(Some)
    };
    let failure = match (paths("affectedTests"), paths("uncertainTests")) {
        (Some(Some(affected)), Some(uncertain)) => match uncertain {
            None => None,
            Some(uncertain) if uncertain.is_empty() => Some("`uncertainTests` is empty; it is left out when empty".into()),
            Some(uncertain) => uncertain
                .iter()
                .find(|path| !affected.contains(path))
                .map(|path| format!("`uncertainTests` lists {path}, which `affectedTests` does not")),
        },
        (Some(Some(_)), None) => Some("`uncertainTests` is not an array of paths".into()),
        _ => Some("not an affected JSON object with an `affectedTests` array of paths".into()),
    };
    RuleVerdict {
        rule: 49,
        answer: id.to_string(),
        line: None,
        outcome: failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail),
        owner: answer_owner(AnswerKind::AffectedJson).to_string(),
    }
}
