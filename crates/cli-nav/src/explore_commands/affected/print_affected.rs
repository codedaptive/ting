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

pub(super) fn print_affected(
    changed: &[String],
    read: &StateRead<(AffectedWalk, Completeness, Vec<String>)>,
    waiting: usize,
    json: bool,
    quiet: bool,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    let (walk, completeness, stale, states) = match read {
        StateRead::Read { value: (walk, completeness, stale), states } => (walk, completeness, stale, states),
        StateRead::Unsettled { states } => return print_unsettled(states, waiting, json, quiet, out, err),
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

fn print_unsettled(
    states: &[LayerState],
    waiting: usize,
    json: bool,
    quiet: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    let mut completeness = unsettled_completeness();
    completeness.add_state_waiting(states, &[], waiting);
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
