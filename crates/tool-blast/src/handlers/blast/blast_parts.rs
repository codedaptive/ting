//! `blast_parts`: the parts of a `blast` answer, read in one state of the index.
//! No sibling test: it reads a real store. The blast rows of crates/ccting/tests/tools/tool_index_state_all.rs
//! (`zit_index_state_blast_answers`) prove it.

use super::{run_blast, BlastArgs, CheckedBlast};
use crate::blast::BlastReport;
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
    let (body, tail) = match checked.format {
        "json" => (format!("{}\n", json_report(&report)), String::new()),
        "markdown" => (String::new(), markdown_report(&report)),
        _ => (String::new(), text_report(&report)),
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
