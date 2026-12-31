use super::render_status_json::render_status_json;
use super::render_status_text::render_status_text;
use super::status_facts::StatusFacts;
use ::tool_support::completeness::{unsettled_json_waiting, unsettled_text_waiting};
use ::cli_support::Glyphs;
use ::store::StateRead;
use std::io::{self, Write};

pub(super) fn write_answer(read: StateRead<StatusFacts>, syncing: bool, json: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    match read {
        StateRead::Read { value, states } => {
            let facts = StatusFacts { layer_states: states, ..value };
            if json {
                writeln!(out, "{}", render_status_json(&facts))
            } else {
                render_status_text(&facts, syncing, g, out)
            }
        }
        StateRead::Unsettled { states } if json => writeln!(out, "{}", unsettled_json_waiting(&states, 0)),
        StateRead::Unsettled { states } => writeln!(out, "{}", unsettled_text_waiting(&states, 0)),
    }
}
