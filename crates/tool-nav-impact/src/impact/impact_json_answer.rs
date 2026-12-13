//! `impact_json_answer`: a `impact` call's JSON answer, one try of its one-state read.

use serde_json::{Map, Value};

use ::server_core::projects::ProjectHandle;
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::symbols::file_miss_note_text;
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;

use super::impact_json;
use super::impact_lookup::ImpactLookup;
use super::look_up_impact::look_up_impact;

/// One try of the JSON answer for `symbol` (SPEC-codegraph-server rules 45, 49 and 53), for
/// `answer_json_in_one_state`: `impact_json` over the full radius of every definition (`look_up_impact`; session focus
/// is not applied, as in the CLI), pretty-printed as `body`, never cut, with an empty `tail`, the lookup's
/// completeness and its used files. A `file` that matched no definition gives the CLI's `note`; a symbol not found has
/// no definitions, the `note` `No symbol "X" found in the index` with its did-you-mean note, and the completeness
/// `not_found_completeness` judges, as the text answer has. A failed store read is `Failed` (`tool_failure`).
pub(crate) fn impact_json_answer(project: &IndexedProject, args: &Map<String, Value>, symbol: &str) -> OneStateAnswer {
    let (body, completeness, used) = match look_up_impact(project, args, symbol) {
        Err(err) => return OneStateAnswer::Failed(tool_failure(&err.to_string())),
        Ok(ImpactLookup::NotFound { depth, file, note, completeness }) => {
            let note = format!("No symbol \"{symbol}\" found in the index{note}");
            (impact_json(symbol, depth, file, false, Some(&note), &[], &[]), completeness, Vec::new())
        }
        Ok(ImpactLookup::Found { depth, file, grouped, radii, completeness, used, .. }) => {
            // Asked only on a miss, because `is_outside_folder` may run git.
            let note = file
                .filter(|_| grouped.filtered_out)
                .map(|f| file_miss_note_text(symbol, f, is_outside_folder(ProjectHandle::root(project), f)));
            let body =
                impact_json(symbol, depth, file, grouped.filtered_out, note.as_deref(), &grouped.groups, &radii);
            (body, completeness, used)
        }
    };
    // Serializing a `Value` cannot fail: every key is a string.
    let body = serde_json::to_string_pretty(&Value::Object(body)).unwrap_or_default();
    OneStateAnswer::Answer { body, tail: String::new(), completeness: Some(completeness), used }
}
