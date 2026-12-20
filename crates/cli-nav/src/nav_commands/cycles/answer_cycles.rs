use super::super::support::NavArgs;
use super::{print_cycles_json, print_cycles_text};
use ::cli_support::Glyphs;
use ::graph::graph::queries::GraphQueryManager;
use ::server_core::projects::ProjectHandle;
use ::store::StateRead;
use ::tool_support::completeness::{
    stale_files, state_completeness_waiting, unsettled_json_waiting, unsettled_text_waiting, used_records,
};
use ::tool_support::project::IndexedProject;
use std::io::Write;

pub(in crate::nav_commands) fn answer_cycles(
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
            let waiting = project.waiting_references(&states);
            let answer = if json {
                unsettled_json_waiting(&states, waiting)
            } else {
                unsettled_text_waiting(&states, waiting)
            };
            writeln!(out, "{answer}").map_err(|error| error.to_string())?;
            return Ok(0);
        }
    };
    let stale = stale_files(project.root(), &used);
    let completeness = state_completeness_waiting(&states, project.waiting_references(&states));
    if json {
        print_cycles_json(&cycles, completeness.as_ref(), &states, &stale, out)
    } else {
        print_cycles_text(&cycles, completeness.as_ref(), &states, &stale, glyphs, out)
    }
    .map_err(|error| error.to_string())?;
    Ok(i32::from(!cycles.is_empty()))
}
