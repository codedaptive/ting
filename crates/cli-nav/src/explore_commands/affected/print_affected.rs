//! `print_affected`: the affected command's report on stdout, with its non-entry lines on
//! stderr under `--quiet` (`codegraph.ts:3118-3139` at `4fdda779`, with the lines of
//! SPEC-ting-server rules 45, 48, 49, 53 and 54).

use super::affected_walk::AffectedWalk;
use ::cli_support::Glyphs;
use ::store::{LayerState, StateRead};
use ::tool_support::completeness::{
    completeness_json, completeness_line, index_state_json, index_state_line, stale_file_lines,
    unsettled_completeness, Completeness,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::io::{self, Write};

/// Rule 48's opening line of the text answer.
const BASIS_LINE: &str = "Tests reached through the code graph, not tests shown to cover the change.";
/// Rule 48's `basis` in the JSON answer.
const BASIS: &str = "graph-reachability";
/// Rule 49's mark after a test reached only through uncertain edges.
const UNCERTAIN_MARK: &str = " [reached only through uncertain edges]";
/// Rule 49's mark under `--quiet`: the start of a stderr line that ends with the marked entry.
const UNCERTAIN_LINE: &str = "Reached only through uncertain edges: ";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AffectedReport<'a> {
    changed_files: &'a [String],
    affected_tests: &'a [String],
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    test_levels: &'a std::collections::BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    uncertain_tests: Vec<&'a String>,
    total_dependents_traversed: usize,
    basis: &'static str,
    completeness: Value,
    index_state: Value,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    stale_files: &'a [String],
}

/// Writes the answer `read` for `changed`: the walk, its completeness and the used files that
/// differ on disk, read in one state of the index.
///
/// - `json` (it wins over `quiet`): on `out`, the pretty object `{changedFiles, affectedTests,
///   uncertainTests, totalDependentsTraversed, basis: "graph-reachability", completeness,
///   indexState, staleFiles}`. `uncertainTests` lists the entries of `affectedTests` reached only
///   through uncertain edges (rule 49), in their order, and only when any; `staleFiles` only when
///   any.
/// - `quiet`: on `out`, one test path per line and nothing else; on `err`, one
///   `Reached only through uncertain edges: <path>` line per marked entry, then the completeness
///   line, a `Stale:` line per stale file and the `Index:` lines.
/// - Otherwise, on `out`: rule 48's opening line, then an info line when there are no tests, else
///   a bold count heading and each path indented in cyan, a test in `uncertain` followed by a dim
///   `[reached only through uncertain edges]`; then one blank line, the completeness line, the
///   `Stale:` lines and the `Index:` lines.
///
/// An unsettled read (every try saw a write) gives the `cut-short` completeness line, with
/// `incomplete-index` added when the last states seen show a layer not complete, and the
/// `Index:` lines (on `err`, with `out` empty, under `quiet`); in JSON `{basis, completeness,
/// indexState}`.
pub(super) fn print_affected(
    changed: &[String],
    read: &StateRead<(AffectedWalk, Completeness, Vec<String>)>,
    json: bool,
    quiet: bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    let (walk, completeness, stale, states) = match read {
        StateRead::Read { value: (walk, completeness, stale), states } => (walk, completeness, stale, states),
        StateRead::Unsettled { states } => return print_unsettled(states, json, quiet, out, err),
    };
    if json {
        let report = AffectedReport {
            changed_files: changed,
            affected_tests: &walk.tests,
            test_levels: &walk.levels,
            uncertain_tests: marked(walk).collect(),
            total_dependents_traversed: walk.traversed,
            basis: BASIS,
            completeness: completeness_json(completeness),
            index_state: index_state_json(states),
            stale_files: stale,
        };
        serde_json::to_writer_pretty(&mut *out, &report)?;
        return writeln!(out);
    }
    if quiet {
        walk.tests.iter().try_for_each(|test| writeln!(out, "{test}"))?;
        marked(walk).try_for_each(|test| writeln!(err, "{UNCERTAIN_LINE}{test}"))?;
        return print_end(completeness, stale, states, err);
    }
    writeln!(out, "{BASIS_LINE}")?;
    print_tests(walk, glyphs, out)?;
    writeln!(out)?;
    print_end(completeness, stale, states, out)
}

/// The entries of `walk.tests` that rule 49 marks, in their order.
fn marked(walk: &AffectedWalk) -> impl Iterator<Item = &String> {
    walk.tests.iter().filter(|test| walk.uncertain.contains(test))
}

/// The answer's end lines on `to`: the completeness line, a `Stale:` line per stale file and the
/// `Index:` lines.
fn print_end(
    completeness: &Completeness,
    stale: &[String],
    states: &[LayerState],
    to: &mut dyn Write,
) -> io::Result<()> {
    writeln!(to, "{}", completeness_line(completeness))?;
    if !stale.is_empty() {
        writeln!(to, "{}", stale_file_lines(stale))?;
    }
    writeln!(to, "{}", index_state_line(states))
}

/// The fork's listing: an info line when there are no tests, else the bold count heading and each path indented in
/// cyan, an uncertain one with its dim mark.
fn print_tests(walk: &AffectedWalk, glyphs: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let c = &glyphs.colors;
    if walk.tests.is_empty() {
        let info = c.paint(c.blue, glyphs.info);
        return writeln!(out, "{info} No test files reached through the code graph from the changed files.");
    }
    let heading = format!("\nAffected test files ({}):\n", walk.tests.len());
    writeln!(out, "{}", c.paint(c.bold, &heading))?;
    for test in &walk.tests {
        let mark = if walk.uncertain.contains(test) { c.paint(c.dim, UNCERTAIN_MARK) } else { String::new() };
        let level = walk.levels.get(test).map(|word| format!(" [{word}]")).unwrap_or_default();
        writeln!(out, "  {}{level}{mark}", c.paint(c.cyan, test))?;
    }
    Ok(())
}

/// The answer of a read whose every try saw a write: rule 54's `cut-short` completeness, with
/// rule 56's `incomplete-index` added from the last states seen, and those states, its lines on
/// `err` under `quiet`.
fn print_unsettled(
    states: &[LayerState],
    json: bool,
    quiet: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    let mut completeness = unsettled_completeness();
    completeness.add_state(states, &[]);
    if json {
        let body = json!({
            "basis": BASIS,
            "completeness": completeness_json(&completeness),
            "indexState": index_state_json(states),
        });
        serde_json::to_writer_pretty(&mut *out, &body)?;
        return writeln!(out);
    }
    let lines = format!("{}\n{}", completeness_line(&completeness), index_state_line(states));
    if quiet {
        return writeln!(err, "{lines}");
    }
    writeln!(out, "{lines}")
}
