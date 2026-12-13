//! `used_records`: the index records of the files an answer used.
//! No sibling test: it reads a real store. `zit_index_state_stale_callers` and `zit_index_state_stale_impact`
//! (crates/tessera/tests/tools/tool_index_state.rs) prove it.

use ::shared::FileRecord;

use tool_support_project::IndexedProject;

/// The records (`file_by_path`, through the graph's store) of the distinct `paths`, first seen first, for the stale
/// test of rule 53 and, for search (its read through `answer_noting_in_one_state` notes them) and node (`settled_files`), the files the tokens-saved baseline starts from (rule 25); callers and callees also read through `answer_noting_in_one_state` but note the files their answer shows instead. Called inside the answer's one-state read, so the records are that state's. A path with no record
/// is left out; a failed read goes to the graph's error slot (`record_error`), which the answer reports as its
/// failure, and is left out.
pub fn used_records<'a>(project: &IndexedProject, paths: impl IntoIterator<Item = &'a str>) -> Vec<FileRecord> {
    let mut seen: Vec<&str> = Vec::new();
    let mut records = Vec::new();
    for path in paths {
        if seen.contains(&path) {
            continue;
        }
        seen.push(path);
        match project.graph().store().file_by_path(path) {
            Ok(record) => records.extend(record),
            Err(error) => project.graph().record_error(error),
        }
    }
    records
}
