use super::AmbientReach;
use crate::cpp::{cpp_namespace_aliases_in, is_cpp_alias_file};
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;

pub(crate) fn cpp_alias_reach(
    old: &dyn ResolutionContext,
    new: &dyn ResolutionContext,
    path: &str,
) -> AmbientReach {
    let mut reach = AmbientReach::default();
    if !is_cpp_alias_file(path) {
        return reach;
    }
    let [before, after] = [old, new].map(|view| {
        cpp_namespace_aliases_in(&view.read_file(path).unwrap_or_default())
    });
    if before != after {
        reach.unknown.extend([Language::C, Language::Cpp]);
    }
    reach
}
