//! `affected_report`: the affected command's work once the changed files are known: the no-files notice, the
//! `--filter` compile, then the walk, its completeness and the report, read in one state of the index
//! (`codegraph.ts:3053-3145` at `4fdda779`; SPEC-ting-server rules 45 to 49, 53 and 54).

use super::affected_completeness::affected_completeness;
use super::affected_filter_matcher::affected_filter_matcher;
use super::affected_walk::AffectedWalk;
use super::collect_affected_tests::collect_affected_tests;
use super::inbound_file_edges::inbound_file_edges;
use super::print_affected::print_affected;
use crate::nav_commands::support::{answer_stale_layer, js_parse_int, warn_rebuild_in_progress, NavArgs};
use ::cli_support::Glyphs;
use ::graph::graph::queries::GraphQueryManager;
use ::server_core::projects::ProjectHandle;
use ::shared::{is_test_path, Edge, FileRecord, Node};
use ::store::StateRead;
use ::tool_support::completeness::{stale_files, used_records, Completeness};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::tool_support::queries_shared::mark_edge;
use std::io::Write;
use std::sync::Arc;

const FAILURE: &str = "Affected analysis failed";

/// With no `changed` file, writes the info line (nothing under `--quiet`) and stops before `--filter` is read, as
/// the fork exits there. Otherwise compiles `--filter` before the project is opened (`open`, the server's open
/// project, never closed here), so a bad pattern fails fast, then writes the rebuild warning on `err` while another
/// process rebuilds the index in the data folder `folder` names (the one `open` opens), and prints the report (`report`; a read every try of which saw a write is an answer,
/// not an error; under `--quiet` only the entries go to `out`, its other lines to `err`).
/// Errs with the whole diagnostic: `Invalid --filter pattern "…": …` for a malformed glob,
/// `Affected analysis failed: …` for a failure to write, open or query.
pub(super) fn affected_report(
    changed: &[String],
    options: &NavArgs,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
    folder: Option<&str>,
    open: &dyn Fn() -> Result<Arc<dyn ProjectHandle>, String>,
) -> Result<(), String> {
    let failure = |error: String| format!("{FAILURE}: {error}");
    if changed.is_empty() {
        if options.options.contains_key("--quiet") {
            return Ok(());
        }
        let c = &glyphs.colors;
        let info = c.paint(c.blue, glyphs.info);
        return writeln!(out, "{info} No files provided. Use file arguments or --stdin.")
            .map_err(|error| failure(error.to_string()));
    }
    // An empty `--filter` is no filter, as the fork's truthiness test reads it.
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
        warn_rebuild_in_progress(handle.root(), folder, glyphs, err)?;
        report(project, changed, options, &is_test, glyphs, out, err)
    })
    .unwrap_or_else(|| Err(format!("the project at {} is not an indexed project", handle.root().display())))
    .map_err(failure)
}

/// Reads the walk of `changed`'s dependents to `--depth` (`parseInt` of it, `"5"` when absent or empty), its
/// completeness and the records of the files it used, all in one state of the index (`IndexedProject::read_state`;
/// SPEC-ting-server rule 54); after the read adds the state's reasons and the used files that differ on disk
/// (`stale_files`, `Completeness::add_state`) and prints the report (`print_affected`: under
/// `--quiet` its entries on `out` and its other lines on `err`). A read that failed over an overlay layer not caught
/// up over its base's new revision answers the guidance naming that layer, with the `not-run` completeness affected
/// carries as a rule 45 answer (`answer_stale_layer`; rule 11): on `out`, or on `err` under `--quiet` without
/// `--json`, since it has no entries. Fails on any other store error the read met.
fn report(
    project: &IndexedProject,
    changed: &[String],
    options: &NavArgs,
    is_test: &dyn Fn(&str) -> bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), String> {
    let depth = options.options.get("--depth").filter(|d| !d.is_empty()).map_or("5", String::as_str);
    let max_depth = js_parse_int(depth);
    let json = options.options.contains_key("--json");
    let quiet = options.options.contains_key("--quiet");
    let read = match project.read_state(|p| Ok(read_affected(p, changed, max_depth, is_test))) {
        Ok(read) => read,
        Err(error) if quiet && !json => return answer_stale_layer(project, true, json, &error, err),
        Err(error) => return answer_stale_layer(project, true, json, &error, out),
    };
    let read = match read {
        StateRead::Read { value: (mut walk, mut completeness, used), states } => {
            // Filter the result, leaving every test a stopping point for the graph walk.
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
            completeness.add_state(&states, &stale);
            StateRead::Read { value: (walk, completeness, stale), states }
        }
        StateRead::Unsettled { states } => StateRead::Unsettled { states },
    };
    print_affected(changed, &read, json, quiet, glyphs, out, err)
        .map_err(|error| error.to_string())
}

/// One try of the read: the walk (`collect_affected_tests`), each step certain unless that dependent has inbound
/// edges and every one is marked (`is_certain`); its completeness over the changed files and every inbound edge the walk read
/// (`affected_completeness`, `cut short by depth <n>` when the depth stopped it); and the records (`used_records`) of
/// the changed files, then every file the walk asked the dependents of, then the tests it reached.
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

/// Whether the step from `dependent` into `file` is certain: no edge of `inbound` comes from `dependent`, or one that
/// does carries neither mark (`mark_edge`, judged from `dependent` to `file`).
fn is_certain(inbound: &[(Edge, String, Node)], dependent: &str, file: &str) -> bool {
    let mut from = inbound.iter().filter(|(_, source, _)| source == dependent).peekable();
    from.peek().is_none()
        || from.any(|(edge, source, _)| {
            let marks = mark_edge(edge.kind, edge.metadata.as_ref(), Some(source), Some(file));
            !marks.name_only && !marks.low_confidence
        })
}
