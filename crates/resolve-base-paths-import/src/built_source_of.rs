//! `built_source_of`: build output the index lacks, as the indexed source it is built from.

use super::built_sources_of::built_sources_of;
use super::indexed_target::indexed_target;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Language;

/// The first source `built_sources_of` names that the index holds; `None` when there is none.
pub fn built_source_of(
    target: &str,
    package_dir: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    built_sources_of(target, package_dir)
        .iter()
        .find_map(|source| indexed_target(source, language, ctx))
}
