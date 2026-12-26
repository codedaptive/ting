//! `impact_json_answer`: a `impact` call's JSON answer, one try of its one-state read.
//! No sibling test: it reads a real store. `crates/tessera/tests/tools/tool_impact_json.rs` proves it.

use serde_json::{Map, Value};

use ::tool_support::folder::is_outside_index;
use ::tool_support::handlers::symbols::file_miss_note_text;
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;

use super::impact_json;
use super::impact_lookup::ImpactLookup;
use super::look_up_impact::look_up_impact;

pub(crate) fn impact_json_answer(project: &IndexedProject, args: &Map<String, Value>, symbol: &str) -> OneStateAnswer {
    let (body, completeness, used) = match look_up_impact(project, args, symbol) {
        Err(err) => return OneStateAnswer::Failed(tool_failure(&err.to_string())),
        Ok(ImpactLookup::NotFound { depth, file, note, completeness }) => {
            let note = format!("No symbol \"{symbol}\" found in the index{note}");
            (impact_json(symbol, depth, file, false, Some(&note), &[], &[]), completeness, Vec::new())
        }
        Ok(ImpactLookup::Found { depth, file, grouped, radii, completeness, used, .. }) => {
            let note = file
                .filter(|_| grouped.filtered_out)
                .map(|f| file_miss_note_text(symbol, f, is_outside_index(project, f)));
            let body =
                impact_json(symbol, depth, file, grouped.filtered_out, note.as_deref(), &grouped.groups, &radii);
            (body, completeness, used)
        }
    };
    let body = serde_json::to_string_pretty(&Value::Object(body)).unwrap_or_default();
    OneStateAnswer::Answer { body, tail: String::new(), completeness: Some(completeness), used }
}
