//! `resolve_relative_import`: a `./x` or `../x` specifier read from the importing file's folder.

use super::extensions_for::extensions_for;
use super::find_source_for_emitted::find_source_for_emitted;
use resolve_base_model::context::ResolutionContext;
use resolve_base_paths::dir_of;
use resolve_base_paths::join_path;
use ::shared_model::Language;

/// The file a relative specifier names: each suffix of the language in order, then the path as written (it may carry
/// its extension), then the source an emitted extension stands for. `require('..')` up to the project root is its
/// `index.js`, so at the root only the `/index.*` suffixes apply. Under `StoreContext` "the file" may be a directory,
/// as in the fork.
pub fn resolve_relative_import(
    import_path: &str,
    from_file: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let relative = join_path(dir_of(from_file), import_path);
    for ext in extensions_for(language) {
        let candidate = if relative.is_empty() {
            match ext.strip_prefix('/') {
                Some(index_file) => index_file.to_string(),
                None => continue,
            }
        } else {
            format!("{relative}{ext}")
        };
        if ctx.file_exists(&candidate) {
            return Some(candidate);
        }
    }
    if ctx.file_exists(&relative) {
        return Some(relative);
    }
    find_source_for_emitted(&relative, language, &|file| ctx.file_exists(file))
}
