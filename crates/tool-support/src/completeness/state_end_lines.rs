use ::store::{IndexCompletion, LayerId, LayerState};
use serde_json::Value;

use super::{
    completeness_line, index_state_line, stale_block, Completeness, CompletenessReason, ReasonKind,
};

const REASON_KINDS: [ReasonKind; 8] = [
    ReasonKind::Unresolved,
    ReasonKind::NameOnly,
    ReasonKind::Dynamic,
    ReasonKind::NotIndexed,
    ReasonKind::Stale,
    ReasonKind::CutShort,
    ReasonKind::IncompleteIndex,
    ReasonKind::NotRun,
];

pub fn state_end_lines(answer: &Value) -> String {
    let mut lines = String::new();
    if let Some(completeness) = answer.get("completeness") {
        let reasons = items(completeness, "reasons").filter_map(reason).collect();
        lines.push_str(&completeness_line(&Completeness {
            reasons,
            ..Default::default()
        }));
        lines.push('\n');
    }
    let stale: Vec<String> = items(answer, "staleFiles")
        .filter_map(Value::as_str)
        .map(String::from)
        .collect();
    lines.push_str(&stale_block(&stale));
    match answer.get("folderRevision") {
        Some(Value::String(revision)) => lines.push_str(&format!("Folder: {revision}\n")),
        Some(Value::Null) => lines.push_str("Folder: no revision\n"),
        _ => {}
    }
    let states: Vec<LayerState> = items(answer, "indexState").map(layer_state).collect();
    if !states.is_empty() {
        lines.push_str(&index_state_line(&states));
        lines.push('\n');
    }
    lines
}

fn items<'a>(value: &'a Value, member: &str) -> impl Iterator<Item = &'a Value> {
    value
        .get(member)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn reason(item: &Value) -> Option<CompletenessReason> {
    let name = item["kind"].as_str()?;
    let kind = REASON_KINDS
        .into_iter()
        .find(|kind| kind.as_str() == name)?;
    Some(CompletenessReason {
        kind,
        detail: item["detail"].as_str()?.to_string(),
    })
}

fn layer_state(item: &Value) -> LayerState {
    LayerState {
        layer: LayerId::new(item["folder"].as_str().unwrap_or_default()),
        recorded_revision: item["revision"].as_str().map(String::from),
        writes: item["writes"].as_u64().unwrap_or_default(),
        completion: IndexCompletion::Complete,
        origin: None,
    }
}
