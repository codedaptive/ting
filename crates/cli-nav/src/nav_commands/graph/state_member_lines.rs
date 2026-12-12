//! The lines a graph answer ends with, from the state members of its JSON object (SPEC-ting-server rules 45,
//! 53 and 56).

use ::store::{IndexCompletion, LayerId, LayerState};
use ::tool_support::completeness::{
    completeness_line, index_state_line, stale_file_lines, Completeness, CompletenessReason, ReasonKind,
};
use serde_json::Value;

/// Every reason kind, so a JSON `kind` finds the one whose `as_str` it is.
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

/// The end of the MCP text answer for the object `value` holds, each line ending "\n":
/// `completeness_line` over the reasons of `completeness` when `value` has that member (an answer rule
/// 45 does not name has it only from an incomplete index, rule 56), then `stale_file_lines` over `staleFiles` when
/// present, then `index_state_line` over `indexState`. The formats are the tools' own; only the
/// values are read back from JSON. `index_state_line` reads a layer's revision and write count
/// alone, so the layer is named by its folder and counted complete.
pub(in crate::nav_commands) fn state_member_lines(value: &Value) -> String {
    let mut lines = String::new();
    if let Some(completeness) = value.get("completeness") {
        let reasons = list(&completeness["reasons"])
            .filter_map(|reason| {
                let named = reason["kind"].as_str();
                let kind = REASON_KINDS.into_iter().find(|kind| Some(kind.as_str()) == named)?;
                Some(CompletenessReason { kind, detail: reason["detail"].as_str()?.to_string() })
            })
            .collect();
        lines.push_str(&format!(
            "{}\n",
            completeness_line(&Completeness { reasons, ..Default::default() })
        ));
    }
    if let Some(stale) = value.get("staleFiles") {
        let stale: Vec<String> = list(stale).filter_map(Value::as_str).map(String::from).collect();
        lines.push_str(&format!("{}\n", stale_file_lines(&stale)));
    }
    let states: Vec<LayerState> = list(&value["indexState"])
        .map(|state| LayerState {
            layer: LayerId::new(state["folder"].as_str().unwrap_or_default()),
            recorded_revision: state["revision"].as_str().map(String::from),
            writes: state["writes"].as_u64().unwrap_or_default(),
            completion: IndexCompletion::Complete,
        })
        .collect();
    format!("{lines}{}\n", index_state_line(&states))
}

/// The items of a JSON array; none for any other value.
fn list(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}
