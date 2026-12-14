//! `render_orphans_answer`: an orphans answer read from one state of the index, as the text the tool returns.

use tool_orphans_run::OrphansAnswer;
use tool_orphans_render::{json_report, text_report};
use store_types::StateRead;
use graph_api::LayerState;
use tool_support_completeness::{completeness_json, completeness_line, reason_details, Completeness, ReasonKind};
use tool_support_state::{index_state_json, index_state_line, stale_block, unsettled_json, unsettled_text};

/// The orphans answer of a one-state read (SPEC-codegraph-server rules 45, 53 and 54). `Guidance` (a refusal before
/// the index was read) is returned as it is, with no `Index:` lines, in either format. `ReadGuidance` gets one
/// completeness (`read_guidance_completeness`: the `not-run` reason giving its why, then `add_state`'s reasons); as
/// text it is its text, a blank line, that completeness line, `stale_block(stale)`, then the `Index:` lines of the
/// states it was read from, with no closing newline; when `json`, it is `read_guidance_json`'s object. A report gets
/// `add_state`'s `incomplete-index` and `stale` reasons (`stale` naming the listed files that differ on disk), `stale`
/// as its `stale_files` and the states it was read from, then is rendered in its own format: text, or JSON with a
/// closing newline. An `Unsettled` read has no report: `unsettled_text`, or when `json` `unsettled_json`, of the last
/// states seen (`cut-short`, and `incomplete-index` when one of them is not complete), with a closing newline.
pub(crate) fn render_orphans_answer(outcome: StateRead<OrphansAnswer>, stale: &[String], json: bool) -> String {
    match outcome {
        StateRead::Read { value: OrphansAnswer::Guidance(text), .. } => text,
        StateRead::Read { value: OrphansAnswer::ReadGuidance { text, why, .. }, states } if json => {
            read_guidance_json(text, &read_guidance_completeness(&why, &states, stale), &states, stale)
        }
        StateRead::Read { value: OrphansAnswer::ReadGuidance { text, why, .. }, states } => {
            let line = completeness_line(&read_guidance_completeness(&why, &states, stale));
            format!("{text}\n\n{line}\n{}{}", stale_block(stale), index_state_line(&states))
        }
        StateRead::Read { value: OrphansAnswer::Report { mut output, json: as_json }, states } => {
            output.completeness.add_state(&states, stale);
            output.index_state = states;
            output.stale_files = stale.to_vec();
            if as_json {
                format!("{}\n", json_report(&output))
            } else {
                text_report(&output)
            }
        }
        StateRead::Unsettled { states } if json => format!("{}\n", unsettled_json(&states)),
        StateRead::Unsettled { states } => format!("{}\n", unsettled_text(&states)),
    }
}

/// The completeness of guidance given after the read (SPEC-codegraph-server rules 45, 46 and 53): the `not-run` reason
/// giving `why` its query did not run, then `add_state`'s reasons for `states` and `stale`.
fn read_guidance_completeness(why: &str, states: &[LayerState], stale: &[String]) -> Completeness {
    let mut completeness = Completeness::default();
    completeness.add(reason_details(ReasonKind::NotRun, 0, &[why]));
    completeness.add_state(states, stale);
    completeness
}

/// Guidance given after the read as a JSON object with a closing newline (SPEC-codegraph-server rules 45, 46 and 53):
/// `message` (the guidance), `completeness` (`read_guidance_completeness`'s), `indexState`, and `staleFiles` only when
/// `stale` is non-empty, in that order (the workspace's serde_json keeps insertion order).
fn read_guidance_json(text: String, completeness: &Completeness, states: &[LayerState], stale: &[String]) -> String {
    let mut value = serde_json::Map::new();
    value.insert("message".into(), text.into());
    value.insert("completeness".into(), completeness_json(completeness));
    value.insert("indexState".into(), index_state_json(states));
    if !stale.is_empty() {
        value.insert("staleFiles".into(), stale.into());
    }
    // Serializing a `Map` cannot fail: every key is a string.
    format!("{}\n", serde_json::to_string_pretty(&value).unwrap_or_default())
}
