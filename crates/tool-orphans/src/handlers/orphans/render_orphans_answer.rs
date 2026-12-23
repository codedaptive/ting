use crate::orphans::OrphansAnswer;
use crate::render::{json_report, text_report};
use ::store::{LayerState, StateRead};
use ::tool_support::completeness::{
    completeness_json, completeness_line, index_state_json, index_state_line, reason_details,
    stale_block, unsettled_json_waiting, unsettled_text_waiting, Completeness, ReasonKind,
};

pub(crate) fn render_orphans_answer(
    outcome: StateRead<OrphansAnswer>,
    stale: &[String],
    json: bool,
    waiting: usize,
) -> String {
    match outcome {
        StateRead::Read {
            value: OrphansAnswer::Guidance(text),
            ..
        } => text,
        StateRead::Read {
            value: OrphansAnswer::ReadGuidance { text, why, .. },
            states,
        } if json => read_guidance_json(
            text,
            &read_guidance_completeness(&why, &states, stale, waiting),
            &states,
            stale,
        ),
        StateRead::Read {
            value: OrphansAnswer::ReadGuidance { text, why, .. },
            states,
        } => {
            let line =
                completeness_line(&read_guidance_completeness(&why, &states, stale, waiting));
            format!(
                "{text}\n\n{line}\n{}{}",
                stale_block(stale),
                index_state_line(&states)
            )
        }
        StateRead::Read {
            value:
                OrphansAnswer::Report {
                    mut output,
                    json: as_json,
                },
            states,
        } => {
            output
                .completeness
                .add_state_waiting(&states, stale, waiting);
            output.index_state = states;
            output.stale_files = stale.to_vec();
            if as_json {
                format!("{}\n", json_report(&output))
            } else {
                text_report(&output)
            }
        }
        StateRead::Unsettled { states } if json => {
            format!("{}\n", unsettled_json_waiting(&states, waiting))
        }
        StateRead::Unsettled { states } => {
            format!("{}\n", unsettled_text_waiting(&states, waiting))
        }
    }
}

fn read_guidance_completeness(
    why: &str,
    states: &[LayerState],
    stale: &[String],
    waiting: usize,
) -> Completeness {
    let mut completeness = Completeness::default();
    completeness.add(reason_details(ReasonKind::NotRun, 0, &[why]));
    completeness.add_state_waiting(states, stale, waiting);
    completeness
}

fn read_guidance_json(
    text: String,
    completeness: &Completeness,
    states: &[LayerState],
    stale: &[String],
) -> String {
    let mut value = serde_json::Map::new();
    value.insert("message".into(), text.into());
    value.insert("completeness".into(), completeness_json(completeness));
    value.insert("indexState".into(), index_state_json(states));
    if !stale.is_empty() {
        value.insert("staleFiles".into(), stale.into());
    }
    format!(
        "{}\n",
        serde_json::to_string_pretty(&value).unwrap_or_default()
    )
}
