use super::call_site_side_effects::call_site_side_effects;
use crate::orphans::references::Place;
use ::extract::{arg_side_effects, CallPosition};
use ::graph::disk::path_within_root_in;
use ::server_core::projects::ProjectHandle;
use ::shared::{read_text, Language};
use ::tool_support::project::IndexedProject;
use std::collections::HashMap;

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

fn file_source(project: &IndexedProject, file: &str) -> Option<(String, Language)> {
    let files = project.file_source();
    let path = path_within_root_in(files, project.root(), file)?;
    let content = read_text(files, &path, u64::MAX)?;
    let record = project.graph().store().file_by_path(file).ok().flatten()?;
    Some((content, record.language))
}
