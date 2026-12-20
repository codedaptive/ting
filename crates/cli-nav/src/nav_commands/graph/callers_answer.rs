use super::super::support::{answer_stale_layer, NavArgs};
use super::{
    callers_cut, graph_json, guidance_answer, not_found_line, print_graph_json, print_graph_text,
    read_graph_answer, state_member_lines, state_members, suggested_names, unlinked_callers_text,
    unsettled_answer, write_answer_end, GraphAnswer,
};
use ::cli_support::{Answered, Glyphs};
use ::server_core::projects::ProjectHandle;
use ::shared::{FileRecord, Node};
use ::store::StateRead;
use ::tool_support::completeness::{
    callers_completeness, not_found_completeness, stale_files, used_records, Completeness,
};
use ::tool_support::handlers::stale_layer_read;
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

pub(super) fn callers_answer(
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    files: &mut Vec<String>,
    out: &mut dyn Write,
) -> Result<Answered, String> {
    let symbol = options.positionals[0].as_str();
    let json = options.options.contains_key("--json");
    let read = project.read_state(|p| {
        let Some((answer, targets)) = read_graph_answer(p, root, "callers", options)? else {
            let completeness = not_found_completeness(p, symbol)?;
            return Ok((Err(suggested_names(p, symbol)), completeness, Vec::new()));
        };
        let (completeness, used, paths) = judge(p, &answer, json);
        Ok((Ok((answer, targets, paths)), completeness, used))
    });
    let read = match read {
        Ok(read) => read,
        Err(error) => {
            let guidance = stale_layer_read(project, true);
            let waiting = guidance.as_ref().map_or(0, |read| project.waiting_for_read(read));
            return answer_stale_layer(guidance, waiting, json, &error, out);
        }
    };
    let (found, mut completeness, used, states) = match read {
        StateRead::Read { value: (found, completeness, used), states } => {
            (found, completeness, used, states)
        }
        StateRead::Unsettled { states } => {
            return unsettled_answer(&states, project.waiting_references(&states), json, out).map(Answered::from);
        }
    };
    let stale = stale_files(ProjectHandle::root(project), &used);
    completeness.add_state_waiting(&states, &stale, project.waiting_references(&states));
    let members = state_members(Some(&completeness), &states, &stale);
    let (answer, targets, paths) = match found {
        Ok(found) => found,
        Err(names) => {
            let names = names?;
            let line = |glyphs: &Glyphs| Ok(not_found_line(symbol, &names, glyphs));
            return guidance_answer(line, glyphs, members, json, out).map(Answered::from);
        }
    };
    if json {
        let mut value = graph_json(&answer);
        if let Value::Object(object) = &mut value {
            object.extend(members);
        }
        print_graph_json(&value, out).map_err(|error| error.to_string())?;
        files.extend(paths);
        return Ok(Answered::from(0));
    }
    let end = state_member_lines(&Value::Object(members));
    let unlinked = unlinked_callers_text(project, "callers", &targets, &answer.collected)?;
    let mut body = Vec::new();
    print_graph_text(&answer, glyphs, &mut body).map_err(|error| error.to_string())?;
    if !unlinked.is_empty() {
        body.extend(format!("\n{unlinked}\n").into_bytes());
    }
    write_answer_end(&String::from_utf8_lossy(&body), &end, out).map_err(|error| error.to_string())?;
    files.extend(paths);
    Ok(Answered::from(0))
}

fn judge(project: &IndexedProject, answer: &GraphAnswer<'_>, json: bool) -> (Completeness, Vec<FileRecord>, Vec<String>) {
    let definitions: Vec<&Node> = answer.collected.iter().flat_map(|entry| &entry.group).collect();
    let (shown, cut) = callers_cut(answer, json);
    let edges = answer.collected.iter().flat_map(|entry| &entry.edges);
    let completeness = callers_completeness(project, definitions.iter().copied(), shown.iter().copied(), edges, cut);
    let paths: Vec<_> = definitions.iter().chain(&shown).map(|node| node.file_path.clone()).collect();
    let used = used_records(project, paths.iter().map(String::as_str));
    (completeness, used, paths)
}
