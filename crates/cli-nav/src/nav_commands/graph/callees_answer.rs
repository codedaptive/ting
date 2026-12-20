use super::super::support::{answer_stale_layer, js_slice_end, NavArgs};
use super::{
    graph_json, guidance_answer, not_found_line, print_graph_json,
    print_graph_text, read_graph_answer, state_member_lines, state_members, suggested_names,
    unsettled_answer, write_answer_end, GraphAnswer,
};
use ::cli_support::{Answered, Glyphs};
use ::server_core::projects::ProjectHandle;
use ::shared::FileRecord;
use ::store::StateRead;
use ::tool_support::completeness::{stale_files, state_completeness_waiting, used_records};
use ::tool_support::handlers::stale_layer_read;
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

pub(super) fn callees_answer(
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<Answered, String> {
    let json = options.options.contains_key("--json");
    let symbol = options.positionals[0].as_str();
    let read = project.read_state(|p| {
        let Some((answer, _)) = read_graph_answer(p, root, "callees", options)? else {
            return Ok((Err(suggested_names(p, symbol)), Vec::new()));
        };
        let used = used_files(p, &answer);
        Ok((Ok(answer), used))
    });
    let read = match read {
        Ok(read) => read,
        Err(error) => {
            let guidance = stale_layer_read(project, false);
            let waiting = guidance.as_ref().map_or(0, |read| project.waiting_for_read(read));
            return answer_stale_layer(guidance, waiting, json, &error, out);
        }
    };
    let (found, used, states) = match read {
        StateRead::Read { value: (found, used), states } => (found, used, states),
        StateRead::Unsettled { states } => {
            return unsettled_answer(&states, project.waiting_references(&states), json, out).map(Answered::from);
        }
    };
    let stale = stale_files(ProjectHandle::root(project), &used);
    let members = state_members(
        state_completeness_waiting(&states, project.waiting_references(&states)).as_ref(),
        &states,
        &stale,
    );
    let answer = match found {
        Ok(answer) => answer,
        Err(names) => {
            let names = names?;
            let line = |glyphs: &Glyphs| Ok(not_found_line(symbol, &names, glyphs));
            return guidance_answer(line, glyphs, members, json, out).map(Answered::from);
        }
    };
    let written = if json {
        let mut value = graph_json(&answer);
        if let Value::Object(object) = &mut value {
            object.extend(members);
        }
        print_graph_json(&value, out)
    } else {
        let mut body = Vec::new();
        print_graph_text(&answer, glyphs, &mut body).map_err(|error| error.to_string())?;
        let end = state_member_lines(&Value::Object(members));
        write_answer_end(&String::from_utf8_lossy(&body), &end, out)
    };
    written.map_err(|error| error.to_string())?;
    Ok(Answered::from(0))
}

fn used_files(project: &IndexedProject, answer: &GraphAnswer<'_>) -> Vec<FileRecord> {
    let definitions = answer.collected.iter().flat_map(|entry| &entry.group);
    let shown = answer
        .collected
        .iter()
        .flat_map(|entry| &entry.nodes[..js_slice_end(entry.nodes.len(), answer.number)]);
    used_records(project, definitions.chain(shown).map(|node| node.file_path.as_str()))
}
