//! `call_sites`: each call site of inline-check paired with whether it passes an argument with side effects (server
//! spec rule 64, reason 5).
//!
//! It reads files on disk and the index's store, so it has no unit test: crates/tessera/tests/tools/
//! xiu_inline_check.rs (`zit_xiu_inline_check_rust`, `zit_xiu_inline_check_python`,
//! `zit_xiu_inline_check_side_effect`) proves it.

use tool_orphans_verdict::call_site_side_effects;
use tool_orphans_references::references::Place;
use ::extract::{arg_side_effects, CallPosition};
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::shared::Language;
use ::tool_support::project::IndexedProject;
use std::collections::HashMap;

/// Each of `places` with its `side_effects`: `call_site_side_effects` of `arg_side_effects` over its file's disk
/// content, in the language the index records for that file. Each file is read once. A file that cannot be read or
/// has no record has arguments that cannot be read, so its call sites count as having side effects.
pub(super) fn call_sites<'p>(project: &IndexedProject, places: &[&'p Place]) -> Vec<(&'p Place, bool)> {
    let mut sources: HashMap<&str, Option<(String, Language)>> = HashMap::new();
    places
        .iter()
        .map(|place| {
            let source = sources.entry(place.file.as_str()).or_insert_with(|| file_source(project, &place.file));
            let side_effects = source.as_ref().is_none_or(|(content, language)| {
                let call = CallPosition { line: place.line, col: place.col, end_col: place.end_col };
                call_site_side_effects(&arg_side_effects(content, *language, call))
            });
            (*place, side_effects)
        })
        .collect()
}

/// The disk content of `file` and the language its index record gives, or None when either cannot be read.
fn file_source(project: &IndexedProject, file: &str) -> Option<(String, Language)> {
    let content = std::fs::read_to_string(path_within_root(project.root(), file)?).ok()?;
    let record = project.graph().store().file_by_path(file).ok().flatten()?;
    Some((content, record.language))
}
