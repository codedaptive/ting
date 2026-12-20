use super::super::graph::{
    describe_symbol_node, guidance_answer, not_found_line,
    state_member_lines, state_members, suggested_names, unsettled_answer, write_answer_end,
};
use super::super::support::{answer_stale_layer, NavArgs};
use super::{
    collect_implementations, implementations_depth, implementations_json,
    print_implementations_text, CollectedImplementations, ImplementationsAnswer,
};
use ::cli_support::{Answered, Glyphs};
use ::graph::graph::go_package::GoPackageReader;
use ::graph::graph::symbol_lookup::{group_definitions, lookup_symbol_nodes};
use ::graph::graph::type_hierarchy::{build_type_hierarchy, can_have_hierarchy};
use ::server_core::projects::ProjectHandle;
use ::shared::{FileRecord, Node};
use ::store::{StateRead, StoreError};
use ::tool_support::completeness::{stale_files, state_completeness_waiting, used_records};
use ::tool_support::folder::is_outside_folder;
use ::tool_support::handlers::symbols::file_miss_note_text;
use ::tool_support::handlers::stale_layer_read;
use ::tool_support::project::IndexedProject;
use serde_json::Value;
use std::io::Write;
use std::path::Path;

enum Found {
    Nothing(Result<Vec<String>, String>),
    NotAType(Node),
    Types {
        filtered_out: bool,
        collected: Vec<CollectedImplementations>,
        used: Vec<FileRecord>,
    },
}

pub(in crate::nav_commands) fn answer_implementations(
    project: &IndexedProject,
    root: &Path,
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> Result<Answered, String> {
    let symbol = options.positionals[0].as_str();
    let json = options.options.contains_key("--json");
    let file = options.options.get("--file").map(String::as_str);
    let depth = implementations_depth(options.options.get("--depth").map(String::as_str));
    let read = project.read_state(|p| read_implementations(p, root, symbol, file, depth));
    let read = match read {
        Ok(read) => read,
        Err(error) => {
            let guidance = stale_layer_read(project, false);
            let waiting = guidance.as_ref().map_or(0, |read| project.waiting_for_read(read));
            return answer_stale_layer(guidance, waiting, json, &error, out);
        }
    };
    let (found, states) = match read {
        StateRead::Read { value, states } => (value, states),
        StateRead::Unsettled { states } => {
            return unsettled_answer(&states, project.waiting_references(&states), json, out).map(Answered::from);
        }
    };
    let used = match &found {
        Found::Types { used, .. } => used.as_slice(),
        Found::Nothing(_) | Found::NotAType(_) => &[],
    };
    let stale = stale_files(ProjectHandle::root(project), used);
    let members = state_members(
        state_completeness_waiting(&states, project.waiting_references(&states)).as_ref(),
        &states,
        &stale,
    );
    let (filtered_out, collected) = match found {
        Found::Nothing(names) => {
            let names = names?;
            let line = |g: &Glyphs| Ok(not_found_line(symbol, &names, g));
            return guidance_answer(line, glyphs, members, json, out).map(Answered::from);
        }
        Found::NotAType(node) => {
            let what = describe_symbol_node(&node);
            let words =
                format!("\"{symbol}\" is {what} — not a type something can implement or extend.");
            let line = |g: &Glyphs| Ok(format!("{} {words}", info(g)));
            return guidance_answer(line, glyphs, members, json, out).map(Answered::from);
        }
        Found::Types { filtered_out, collected, .. } => (filtered_out, collected),
    };
    let answer = ImplementationsAnswer {
        symbol,
        depth,
        file,
        filtered_out,
        note: file
            .filter(|_| filtered_out)
            .map(|file| file_miss_note_text(symbol, file, is_outside_folder(root, file))),
        collected,
    };
    let written = if json {
        let mut value = implementations_json(&answer);
        if let Value::Object(object) = &mut value {
            object.extend(members);
        }
        let text = serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?;
        writeln!(out, "{text}")
    } else {
        let mut body = Vec::new();
        print_implementations_text(&answer, glyphs, &mut body).map_err(|error| error.to_string())?;
        let end = state_member_lines(&Value::Object(members));
        write_answer_end(&String::from_utf8_lossy(&body), &end, out)
    };
    written.map(|()| Answered::from(0)).map_err(|error| error.to_string())
}

fn read_implementations(
    project: &IndexedProject,
    root: &Path,
    symbol: &str,
    file: Option<&str>,
    depth: u32,
) -> Result<Found, StoreError> {
    let packages = GoPackageReader::new(root);
    let package_of = |path: &str| packages.package_of(path);
    let found = lookup_symbol_nodes(project, symbol, Some(&package_of)).nodes;
    let Some(first) = found.first() else {
        return Ok(Found::Nothing(suggested_names(project, symbol)));
    };
    let targets: Vec<Node> =
        found.iter().filter(|node| can_have_hierarchy(node)).cloned().collect();
    if targets.is_empty() {
        return Ok(Found::NotAType(first.clone()));
    }
    let grouped = group_definitions(&targets, file);
    let collected = collect_implementations(
        grouped.groups,
        depth,
        &mut |focus| build_type_hierarchy(project.graph(), focus, false),
        &mut |path| std::fs::read_to_string(root.join(path)).ok(),
    );
    let shown = collected
        .iter()
        .flat_map(|entry| entry.group.iter().chain(entry.rows.iter().map(|row| &row.node)));
    let used = used_records(project, shown.map(|node| node.file_path.as_str()));
    Ok(Found::Types { filtered_out: grouped.filtered_out, collected, used })
}

fn info(glyphs: &Glyphs) -> String {
    glyphs.colors.paint(glyphs.colors.blue, glyphs.info)
}
