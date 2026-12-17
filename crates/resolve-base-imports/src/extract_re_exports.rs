//! `extract_re_exports`: a file's re-exports.

use super::extract_python_re_exports::extract_python_re_exports;
use super::find_named_reexports::find_named_reexports;
use super::find_named_reexports::find_wildcard_reexports;
use super::strip_js_comments::strip_js_comments;
use resolve_base_model::types::ReExport;
use ::shared_model::Language;

/// The re-exports of a file's text, used to chase a symbol through barrel files. Python's are its `from X import`
/// lines (fork import-resolver.ts:2635). JS/TS's are wildcards (`export * from`, `export * as ns from`) first, then
/// named ones (`export { a, b as c } from`, `export { default as Foo } from`, and TypeScript's `type` forms of each);
/// comments are stripped first so a commented-out `// export { x } from '...'` makes no phantom edge. Empty for every
/// other language.
pub fn extract_re_exports(content: &str, language: Language) -> Vec<ReExport> {
    use ::shared_model::language::Language::*;
    if language == Python {
        return extract_python_re_exports(content);
    }
    if !matches!(language, Typescript | Javascript | Tsx | Jsx | Arkts) {
        return Vec::new();
    }
    let cleaned = strip_js_comments(content);
    let mut out = find_wildcard_reexports(&cleaned);
    out.extend(find_named_reexports(&cleaned));
    out
}
