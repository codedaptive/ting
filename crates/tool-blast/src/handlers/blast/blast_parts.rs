//! `blast_parts`: the parts of a `blast` answer, read in one state of the index.
//! No sibling test: it reads a real store. The blast rows of crates/tessera/tests/tools/tool_index_state_all.rs
//! (`zit_index_state_blast_answers`) prove it.

use super::{run_blast, BlastArgs, CheckedBlast};
use crate::blast::BlastReport;
use ::server_core::projects::ProjectHandle;
use crate::jin::{jin_json, jin_lines, jin_tests_for, JinTest};
use crate::render::{json_report, markdown_report, text_report};
use ::tool_support::completeness::used_records;
use ::tool_support::handlers::{tool_failure, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use ::tool_support::queries_shared::store_over;

/// `run_blast` over `project`'s store, as the answer's parts: the used files are every file the report names, and
/// the answer has no completeness line of its own. A failed store read is `Failed` (`tool_failure`). JSON is the `body` with its
/// one closing newline, so `indexState` is spliced into the report object. Text and markdown are the `tail` with an
/// empty body: a blast report is never cut (the CLI prints the same answer whole), and the `tail` is the part
/// `one_state_text` keeps whole; its closing newline is trimmed because the footer starts with its own blank line.
pub(crate) fn blast_parts(project: &IndexedProject, checked: &CheckedBlast, args: &BlastArgs) -> OneStateAnswer {
    let report = match run_blast(&store_over(project.graph().store()), checked, args) {
        Ok(report) => report,
        Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
    };
    let used = used_records(project, named_paths(&report));
    let changed: Vec<String> = report.changed.iter().map(|file| file.path.clone()).collect();
    let jin = jin_tests_for(project.root(), &changed).unwrap_or_default();
    let (body, tail) = match checked.format {
        "json" => (format!("{}\n", with_jin_json(&json_report(&report), &jin)), String::new()),
        "markdown" => (String::new(), with_jin_lines(markdown_report(&report), &jin)),
        _ => (String::new(), with_jin_lines(text_report(&report), &jin)),
    };
    let tail = tail.strip_suffix('\n').unwrap_or(&tail).to_string();
    OneStateAnswer::Answer { body, tail, completeness: None, used }
}

/// The files `report` names, with repeats: the changed files, the seeds' files, the dependents' files, and under a
/// focus the files of the dependents outside it.
fn named_paths(report: &BlastReport) -> impl Iterator<Item = &str> {
    let outside = report.outside_focus.iter().flat_map(|outside| &outside.modules).flat_map(|module| &module.files);
    report
        .changed
        .iter()
        .map(|file| file.path.as_str())
        .chain(report.seeds.iter().map(|seed| seed.node.path.as_str()))
        .chain(report.impacted.iter().map(|hit| hit.node.path.as_str()))
        .chain(outside.map(String::as_str))
}

/// `report` with Jin's lines after it (unchanged when Jin registered no test on the changed files).
fn with_jin_lines(report: String, jin: &[JinTest]) -> String {
    let lines = jin_lines(jin);
    if lines.is_empty() {
        return report;
    }
    format!("{}\n{}\n", report.trim_end_matches('\n'), lines.join("\n"))
}

/// The JSON report with Jin's tests merged in when there are any.
fn with_jin_json(report: &str, jin: &[JinTest]) -> String {
    match (jin.is_empty(), serde_json::from_str::<serde_json::Value>(report)) {
        (false, Ok(mut value)) => {
            jin_json(&mut value, jin);
            value.to_string()
        }
        _ => report.to_string(),
    }
}
