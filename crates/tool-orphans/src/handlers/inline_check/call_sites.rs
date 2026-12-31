use super::call_site_side_effects::call_site_side_effects;
use crate::orphans::references::Place;
use ::extract::{arg_side_effects, CallPosition};
use ::shared::Language;
use ::tool_support::folder::{view_file_bytes, SparseTop};
use ::tool_support::project::IndexedProject;
use std::collections::HashMap;

pub(super) fn call_sites<'p>(
    project: &IndexedProject,
    top: &SparseTop,
    places: &[&'p Place],
) -> Vec<(&'p Place, bool)> {
    let mut sources: HashMap<&str, Option<(String, Language)>> = HashMap::new();
    places
        .iter()
        .map(|place| {
            let source = sources.entry(place.file.as_str()).or_insert_with(|| file_source(project, top, &place.file));
            let side_effects = source.as_ref().is_none_or(|(content, language)| {
                let call = CallPosition { line: place.line, col: place.col, end_col: place.end_col };
                call_site_side_effects(&arg_side_effects(content, *language, call))
            });
            (*place, side_effects)
        })
        .collect()
}

fn file_source(project: &IndexedProject, top: &SparseTop, file: &str) -> Option<(String, Language)> {
    let content = String::from_utf8(view_file_bytes(project, top, file).ok().flatten()?).ok()?;
    let record = project.graph().store().file_by_path(file).ok().flatten()?;
    Some((content, record.language))
}
