//! `find_source_for_emitted`: the source file a specifier naming the emitted extension stands for.

use super::is_esm_language::is_esm_language;
use ::shared_model::Language;

/// Emitted extension, then the source extensions it stands for.
const EMITTED_TO_SOURCE: &[(&str, &[&str])] = &[
    (".js", &[".ts", ".tsx", ".d.ts"]),
    (".jsx", &[".tsx"]),
    (".mjs", &[".mts", ".d.mts"]),
    (".cjs", &[".cts", ".d.cts"]),
];

/// TypeScript under `node16`, `nodenext` or `bundler` writes the emitted extension in the specifier (`./util.js` for
/// `util.ts`, `.mjs` for `.mts`, `.cjs` for `.cts`), and no file of that name exists. Returns the first source
/// candidate `exists` accepts; `None` when the path has no emitted extension or none of its sources exists. Only the
/// first matching emitted extension is tried, as in the fork.
pub fn find_source_for_emitted(
    path: &str,
    language: Language,
    exists: &dyn Fn(&str) -> bool,
) -> Option<String> {
    if !is_esm_language(language) {
        return None;
    }
    let (emitted, sources) = EMITTED_TO_SOURCE
        .iter()
        .find(|(emitted, _)| path.ends_with(emitted))?;
    let stem = &path[..path.len() - emitted.len()];
    sources
        .iter()
        .map(|ext| format!("{stem}{ext}"))
        .find(|candidate| exists(candidate))
}
