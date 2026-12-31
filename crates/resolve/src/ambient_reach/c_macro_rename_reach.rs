use super::AmbientReach;
use crate::cpp::{index_c_macro_renames, is_c_header_file};
use ::resolve_base::context::ResolutionContext;
use std::collections::BTreeSet;

pub(crate) fn c_macro_rename_reach(
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    path: &str,
) -> AmbientReach {
    let mut reach = AmbientReach::default();
    if !is_c_header_file(path) {
        return reach;
    }
    let [before, after] = [old, new].map(|view| {
        index_c_macro_renames(&view.read_file(path).unwrap_or_default())
            .into_iter()
            .collect::<BTreeSet<_>>()
    });
    for (name, target) in before.symmetric_difference(&after) {
        reach.target_names.extend([name.clone(), target.clone()]);
    }
    reach.parked_keys.clone_from(&reach.target_names);
    reach
}
