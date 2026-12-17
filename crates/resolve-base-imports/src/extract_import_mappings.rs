//! `extract_import_mappings`: the names a file imports.

use super::extract_java_imports::extract_java_imports;
use super::extract_js_imports::extract_js_imports;
use super::extract_python_imports::extract_python_imports;
use resolve_base_model::types::ImportMapping;
use ::shared_model::Language;

/// The import mappings of a file. The ES-module family reads ES imports and `require`s from the file; Svelte, Vue and
/// Astro single-file components import through plain ES6 in their script block (the import scan is safe over the
/// whole file, markup and styles included, because it only matches `import ... from '...'`). Python reads its
/// `from X import` and module-level `import` statements (`extract_python_imports`). Java and Kotlin read their
/// `import [static] a.b.C` statements, Kotlin's `as` aliases among them (`extract_java_imports`, fork
/// import-resolver.ts:2000-2001). Every other language returns none until its resolver is ported.
pub fn extract_import_mappings(
    _file_path: &str,
    content: &str,
    language: Language,
) -> Vec<ImportMapping> {
    use ::shared_model::language::Language::*;
    match language {
        Typescript | Javascript | Tsx | Jsx | Arkts | Svelte | Vue | Astro => {
            extract_js_imports(content)
        }
        Python => extract_python_imports(content),
        Java | Kotlin => extract_java_imports(content),
        _ => Vec::new(),
    }
}
