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
    let read = project.read_state(|p| {
        let mut files = p.graph().store().all_files()?;
        files.retain(|file| file.is_test() && level.is_none_or(|word| file.test_level.as_ref() == Some(word)));
        Ok(files)
    });
    let (tests, states) = match read {
        Ok(StateRead::Read { value, states }) => (value, states),
        Ok(StateRead::Unsettled { states }) => {
            return unsettled_answer(&states, project.waiting_references(&states), json, out).map(Answered::from);
        }
        Err(error) => {
            let guidance = stale_layer_read(project, false);
            let waiting = guidance.as_ref().map_or(0, |read| project.waiting_for_read(read));
            return answer_stale_layer(guidance, waiting, json, &error, out);
        }
    };
    let stale = stale_files(project.root(), &tests);
    let members = state_members(
        state_completeness_waiting(&states, project.waiting_references(&states)).as_ref(),
        &states,
        &stale,
    );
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nav_commands::support::{empty_file_record, write_empty_files};
    use ::shared::{FileRecord, Language};
    use ::tool_support::project::test_project::TestProject;

    #[test]
    fn indexed_declarations_override_paths_and_filter_by_exact_level() {
        let files = [
            FileRecord { test_level: Some("zut-2".into()), ..empty_file_record("src/a.rs", Language::Rust, 1) },
            empty_file_record("src/b.rs", Language::Rust, 1),
            empty_file_record("tests/c.rs", Language::Rust, 1),
            FileRecord { test_level: Some("zit".into()), ..empty_file_record("tests/d.rs", Language::Rust, 1) },
        ];
        let fixture = TestProject::with_rows("tests-list", &[], &[], &files, false);
        write_empty_files(fixture.root(), &files);
        let project = fixture.open();
        let run = |level: Option<&str>| {
            let mut args = NavArgs::default();
            args.options.insert("--json".into(), "true".into());
            if let Some(word) = level {
                args.options.insert("--level".into(), word.into());
            }
            let mut out = Vec::new();
            tests_command(&project, &args, &mut out).unwrap();
            serde_json::from_slice::<Value>(&out).unwrap()
        };
        let all = run(None);
        assert_eq!(all["tests"], json!([
            {"path": "src/a.rs", "level": "zut-2", "source": "declared"},
            {"path": "tests/c.rs", "level": null, "source": "by-path"},
            {"path": "tests/d.rs", "level": "zit", "source": "declared"}
        ]));
        assert!(all["indexState"].is_array());
        assert_eq!(run(Some("zut-2"))["tests"], json!([all["tests"][0]]));
        assert_eq!(run(Some("zut"))["tests"], json!([]));
    }
}
