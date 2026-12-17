//! `try_with_extensions`: the file a base path names, with the language's suffixes.

use super::extensions_for::extensions_for;
use super::find_source_for_emitted::find_source_for_emitted;
use super::indexed_spelling::indexed_spelling;
use resolve_base_model::context::ResolutionContext;
use ::shared_model::Language;

/// The file `base` names on disk: with each suffix the language tries, as it is, or as an emitted `.js` standing for a
/// source file; each spelled as the index keys it. Under `StoreContext` "the file" may be a directory, as in the fork.
pub fn try_with_extensions(
    base: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    for ext in extensions_for(language) {
        let candidate = indexed_spelling(&format!("{base}{ext}"), language);
        if ctx.file_exists(&candidate) {
            return Some(candidate);
        }
    }
    let as_is = indexed_spelling(base, language);
    if ctx.file_exists(&as_is) {
        return Some(as_is);
    }
    find_source_for_emitted(&as_is, language, &|file| ctx.file_exists(file))
}
