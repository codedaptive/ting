use super::affected_completeness::affected_completeness;
use super::affected_filter_matcher::affected_filter_matcher;
use super::affected_walk::AffectedWalk;
use super::collect_affected_tests::collect_affected_tests;
use super::inbound_file_edges::inbound_file_edges;
use super::print_affected::print_affected;
use crate::nav_commands::support::{answer_stale_layer, js_parse_int, warn_rebuild_in_progress, NavArgs};
use ::cli_support::{Answered, Glyphs};
use ::graph::graph::queries::GraphQueryManager;
use ::server_core::projects::ProjectHandle;
use ::shared::{is_test_path, Edge, FileRecord, Node};
use ::store::StateRead;
use ::tool_support::completeness::{stale_files, used_records, Completeness};
use ::tool_support::handlers::stale_layer_read;
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::tool_support::queries_shared::mark_edge;
use std::io::Write;
use std::sync::Arc;

const FAILURE: &str = "Affected analysis failed";

pub(super) fn affected_report(
    changed: &[String],
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
    rebuild_in_progress: bool,
    open: &dyn Fn() -> Result<Arc<dyn ProjectHandle>, String>,
) -> Result<Answered, String> {
    let failure = |error: String| format!("{FAILURE}: {error}");
    if changed.is_empty() {
        if options.options.contains_key("--quiet") {
            return Ok(Answered::from(0));
        }
        let c = &glyphs.colors;
        let info = c.paint(c.blue, glyphs.info);
        return writeln!(out, "{info} No files provided. Use file arguments or --stdin.")
            .map(|()| Answered::from(0))
            .map_err(|error| failure(error.to_string()));
    }
    let filter = match options.options.get("--filter").filter(|p| !p.is_empty()) {
        None => None,
        Some(pattern) => Some(
            affected_filter_matcher(pattern)
                .map_err(|error| format!("Invalid --filter pattern \"{pattern}\": {error}"))?,
        ),
    };
    let is_test = |path: &str| filter.as_ref().map_or_else(|| is_test_path(path), |matches| matches(path));
    let handle = open().map_err(failure)?;
    with_indexed_project(handle.as_ref(), |project| {
        warn_rebuild_in_progress(rebuild_in_progress, glyphs, err)?;
        report(project, changed, options, &is_test, glyphs, out, err)
    })
    .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", handle.root().display())))
    .map_err(failure)
}

fn report(
    project: &IndexedProject,
    changed: &[String],
    options: &NavArgs,
    is_test: &dyn Fn(&str) -> bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Answered, String> {
    let depth = options.options.get("--depth").filter(|d| !d.is_empty()).map_or("5", String::as_str);
    let max_depth = js_parse_int(depth);
    let json = options.options.contains_key("--json");
    let quiet = options.options.contains_key("--quiet");
    let read = match project.read_state(|p| Ok(read_affected(p, changed, max_depth, is_test))) {
        Ok(read) => read,
        Err(error) => {
            let guidance = stale_layer_read(project, true);
            let waiting = guidance.as_ref().map_or(0, |read| project.waiting_for_read(read));
            return answer_stale_layer(guidance, waiting, json, &error, if quiet && !json { err } else { out });
        }
    };
    let waiting = project.waiting_for_read(&read);
    let read = match read {
        StateRead::Read { value: (mut walk, mut completeness, used), states } => {
            let level = options.options.get("--level");
            for file in &used {
                if let Some(word) = &file.test_level {
                    if walk.tests.binary_search(&file.path).is_ok() && level.is_none_or(|l| l == word) {
                        walk.levels.insert(file.path.clone(), word.clone());
                    }
                }
            }
            if level.is_some() {
                walk.tests.retain(|path| walk.levels.contains_key(path));
            }
            let stale = stale_files(project.root(), &used);
            completeness.add_state_waiting(&states, &stale, waiting);
            StateRead::Read { value: (walk, completeness, stale), states }
        }
        StateRead::Unsettled { states } => StateRead::Unsettled { states },
    };
    print_affected(changed, &read, waiting, json, quiet, glyphs, out, err)
        .map(|()| Answered::from(0))
        .map_err(|error| error.to_string())
}

fn read_affected(
    p: &IndexedProject,
    changed: &[String],
    max_depth: f64,
    is_test: &dyn Fn(&str) -> bool,
) -> (AffectedWalk, Completeness, Vec<FileRecord>) {
    let queries = GraphQueryManager::new(p.graph());
    let mut walked = Vec::new();
    let mut asked = Vec::new();
    let walk = collect_affected_tests(changed, max_depth, is_test, &mut |file| {
        let inbound = inbound_file_edges(p.graph(), file);
        let steps = queries
            .get_file_dependents(file)
            .into_iter()
            .map(|dependent| {
                let certain = is_certain(&inbound, &dependent, file);
                (dependent, certain)
            })
            .collect();
        walked.extend(inbound);
        asked.push(file.to_string());
        steps
    });
    let completeness = affected_completeness(p, changed, &walked, walk.cut_short.then_some(max_depth));
    let used = used_records(p, changed.iter().chain(&asked).chain(&walk.tests).map(String::as_str));
    (walk, completeness, used)
}

fn is_certain(inbound: &[(Edge, String, Node)], dependent: &str, file: &str) -> bool {
    let mut from = inbound.iter().filter(|(_, source, _)| source == dependent).peekable();
    from.peek().is_none()
        || from.any(|(edge, source, _)| {
            let marks = mark_edge(edge.kind, edge.metadata.as_ref(), Some(source), Some(file));
            !marks.name_only && !marks.low_confidence
        })
}
