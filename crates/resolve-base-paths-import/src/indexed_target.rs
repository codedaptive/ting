//! `indexed_target`: a target as a file the index holds.

use super::extensions_for::extensions_for;
use super::find_source_for_emitted::find_source_for_emitted;
use super::indexed_spelling::indexed_spelling;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Language;

/// `target` as written, with the language's suffixes, or as the source of an emitted `.js`. Only the index counts:
/// build output a developer has built locally is on disk, but nothing links to it.
pub fn indexed_target(
    target: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let as_is = indexed_spelling(target, language);
    if ctx.is_indexed_file(&as_is) {
        return Some(as_is);
    }
    for ext in extensions_for(language) {
        let candidate = indexed_spelling(&format!("{target}{ext}"), language);
        if ctx.is_indexed_file(&candidate) {
            return Some(candidate);
        }
    }
    find_source_for_emitted(&as_is, language, &|file| ctx.is_indexed_file(file))
}
