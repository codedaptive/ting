use super::super::graph::{state_member_lines, state_members, unsettled_answer};
use super::super::support::{answer_stale_layer, NavArgs};
use ::cli_support::Answered;
use ::server_core::projects::ProjectHandle;
use ::store::StateRead;
use ::tool_support::completeness::{stale_files, state_completeness_waiting};
use ::tool_support::handlers::stale_layer_read;
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::io::Write;

pub(in crate::nav_commands) fn tests_command(
    project: &IndexedProject,
    options: &NavArgs,
    out: &mut dyn Write,
) -> Result<Answered, String> {
    let json = options.options.contains_key("--json");
    let level = options.options.get("--level");
    let read = project.read_state_counted(|p| {
        let mut files = p.graph().store().all_files()?;
        files.retain(|file| file.is_test() && level.is_none_or(|word| file.test_level.as_ref() == Some(word)));
        Ok(files)
    });
    let (tests, states, waiting) = match read {
        Ok((StateRead::Read { value, states }, waiting)) => (value, states, waiting),
        Ok((StateRead::Unsettled { states }, waiting)) => {
            return unsettled_answer(&states, waiting, json, out).map(Answered::from);
        }
        Err(error) => {
            let guidance = stale_layer_read(project, false);
            return answer_stale_layer(guidance, json, &error, out);
        }
    };
    let stale = stale_files(project.root(), &tests);
    let members = state_members(state_completeness_waiting(&states, waiting).as_ref(), &states, &stale);
    let mut rows = Vec::new();
    for file in tests {
        let source = if file.test_level.is_some() { "declared" } else { "by-path" };
        if json {
            rows.push(json!({"path": file.path, "level": file.test_level, "source": source}));
        } else {
            let level = file.test_level.as_deref().unwrap_or("");
            writeln!(out, "{}\t{level}\t{source}", file.path).map_err(|e| e.to_string())?;
        }
    }
    if json {
        let mut answer = Map::from_iter([("tests".into(), Value::Array(rows))]);
        answer.extend(members);
        serde_json::to_writer_pretty(&mut *out, &answer).map_err(|e| e.to_string())?;
        writeln!(out).map_err(|e| e.to_string())?;
    } else {
        write!(out, "{}", state_member_lines(&Value::Object(members))).map_err(|e| e.to_string())?;
    }
    Ok(Answered::from(0))
}
