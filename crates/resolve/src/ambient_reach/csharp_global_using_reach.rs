use super::qualified_prefix_names::qualified_prefix_names;
use super::AmbientReach;
use crate::name_match::csharp_scope::csharp_global_usings_in;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;
use std::collections::BTreeSet;

pub(crate) fn csharp_global_using_reach(
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    path: &str,
) -> AmbientReach {
    let [before, after] = [old, new].map(|view| {
        csharp_global_usings_in(&view.read_file(path).unwrap_or_default())
            .into_iter()
            .collect::<BTreeSet<_>>()
    });
    let mut reach = AmbientReach::default();
    for namespace in before.symmetric_difference(&after) {
        let prefix = format!("{namespace}::");
        for view in [old, new] {
            reach.target_names.extend(qualified_prefix_names(view, Language::Csharp, &prefix));
        }
    }
    reach.parked_keys.clone_from(&reach.target_names);
    reach
}
