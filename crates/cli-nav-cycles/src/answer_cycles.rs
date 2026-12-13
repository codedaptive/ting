//! The `cycles` answer over an opened index (fork 4fdda779 src/bin/codegraph.ts:3174-3192), read in one
//! state of the index and naming it (SPEC-ting-server rules 53, 54 and 56).

use cli_nav_support::NavArgs;
use super::print_cycles_json::print_cycles_json;
use super::print_cycles_text::print_cycles_text;
use ::cli_support::Glyphs;
use ::graph::graph::queries::GraphQueryManager;
use ::server_core::projects::ProjectHandle;
use ::store::StateRead;
use ::tool_support::completeness::{
    stale_files, state_completeness, unsettled_json, unsettled_text, used_records,
};
use ::tool_support::project::IndexedProject;
use std::io::Write;

/// Reads the project's import cycles and the records of the files they name in one state of the index
/// (`read_state`), then prints them as JSON (`--json`) or text with that state, the named files that
/// differ on disk (`stale_files`) and, from an unfinished or unrecorded index, rule 56's `incomplete-index`
/// completeness alone (`state_completeness`; none from a finished one, since rule 45 does not name
/// cycles), and returns 1 when there are any cycles and 0 when there are none, so the
/// whole report is written before the status (the fork sets `process.exitCode`, 3192). A read every try of
/// which saw a write prints `unsettled_json` or `unsettled_text` and a newline, status 0. A store error the
/// read met is an `Err`, never an empty report.
pub fn answer_cycles(
    project: &IndexedProject,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<i32, String> {
    let json = options.options.contains_key("--json");
    let read = project
        .read_state(|p| {
            let cycles = GraphQueryManager::new(p.graph()).find_circular_dependencies();
            let used = used_records(p, cycles.iter().flatten().map(String::as_str));
            Ok((cycles, used))
        })
        .map_err(|error| error.to_string())?;
    let (cycles, used, states) = match read {
        StateRead::Read { value: (cycles, used), states } => (cycles, used, states),
        StateRead::Unsettled { states } => {
            let answer = if json { unsettled_json(&states) } else { unsettled_text(&states) };
            writeln!(out, "{answer}").map_err(|error| error.to_string())?;
            return Ok(0);
        }
    };
    let stale = stale_files(project.root(), &used);
    let completeness = state_completeness(&states);
    if json {
        print_cycles_json(&cycles, completeness.as_ref(), &states, &stale, out)
    } else {
        print_cycles_text(&cycles, completeness.as_ref(), &states, &stale, glyphs, out)
    }
    .map_err(|error| error.to_string())?;
    Ok(i32::from(!cycles.is_empty()))
}
