//! `xiu_state_lines`: the lines (server spec rules 45, 53 and 55) that end every Xiu command's text answer: its
//! completeness, its stale files, the folder's own revision when the answer carries `folderRevision`, and the
//! index states it was read from. An answer that carries none of them, as `parse-check`'s does, gets no lines.

use ::store::{IndexCompletion, LayerId, LayerState};
use ::tool_support::completeness::{index_state_line, stale_block};
use serde_json::Value;

/// The completeness line when `answer["completeness"]` is an object (`completeness_line`); then one
/// `Stale: <path>` line per path of `stale`, then per string of `answer["staleFiles"]`, each path once
/// (`stale_block`); then the `Folder:` line when the answer carries `folderRevision` (`folder_line`); then one
/// `Index: <revision> write <writes>` line per entry of `answer["indexState"]`, top layer first
/// (`index_state_line`). Each line ends "\n"; empty when the answer has none of them.
pub(crate) fn xiu_state_lines(stale: &[String], answer: &Value) -> String {
    let named = answer["staleFiles"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let mut paths: Vec<String> = Vec::new();
    for path in stale.iter().map(String::as_str).chain(named) {
        if !paths.iter().any(|kept| kept == path) {
            paths.push(path.to_string());
        }
    }
    // `index_state_line` reads a layer's revision and write count alone, so the layer is named by its folder and
    // counted complete.
    let states: Vec<LayerState> = answer["indexState"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|state| LayerState {
            layer: LayerId::new(state["folder"].as_str().unwrap_or_default()),
            recorded_revision: state["revision"].as_str().map(String::from),
            writes: state["writes"].as_u64().unwrap_or_default(),
            completion: IndexCompletion::Complete,
        })
        .collect();
    let index = index_state_line(&states);
    let index_block = if index.is_empty() { index } else { format!("{index}\n") };
    format!(
        "{}{}{}{index_block}",
        completeness_line(&answer["completeness"]),
        stale_block(&paths),
        folder_line(answer)
    )
}

/// `Folder: <rev>\n` when `answer["folderRevision"]` is a string, `Folder: no revision\n` when it is null (rule 55);
/// empty when the key is absent or holds any other type.
fn folder_line(answer: &Value) -> String {
    match answer.get("folderRevision") {
        Some(Value::String(revision)) => format!("Folder: {revision}\n"),
        Some(Value::Null) => "Folder: no revision\n".to_string(),
        _ => String::new(),
    }
}

/// `Complete.\n` when `completeness["complete"]` is true; else `May be missing edges: ` and each reason's `detail`
/// joined with "; " in the answer's order, then "\n". Empty when `completeness` is not an object.
fn completeness_line(completeness: &Value) -> String {
    if !completeness.is_object() {
        return String::new();
    }
    if completeness["complete"] == true {
        return "Complete.\n".to_string();
    }
    let details: Vec<&str> = completeness["reasons"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|reason| reason["detail"].as_str().unwrap_or_default())
        .collect();
    format!("May be missing edges: {}\n", details.join("; "))
}
