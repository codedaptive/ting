//! Reading imports and re-exports out of JS/TS, Python, Java and Kotlin text (fork `import-resolver.ts`:
//! `extractImportMappings`, `extractJavaImports`, `extractReExports` and their helpers). Hand-scanned where the fork
//! uses look-around regexes.

mod boundary_before;
mod clean_specifier_list;
mod es_import;
mod extract_import_mappings;
mod extract_java_imports;
mod extract_js_imports;
mod extract_python_imports;
mod extract_python_path_imports;
mod extract_python_re_exports;
mod extract_re_exports;
mod extract_require_mappings;
mod find_es_imports;
mod find_named_reexports;
mod find_wildcard_reexports;
mod ident_end;
mod is_id_continue;
mod is_id_start;
mod js_space;
mod match_es_import;
mod parse_braced_list;
mod parse_default_binding;
mod parse_from_clause;
mod parse_import_modifier;
mod parse_namespace_binding;
mod parse_specifier;
mod python_from_import;
mod python_from_imports;
mod python_star_exports;
mod skip_whitespace;
mod specifier;
mod split_specifier_list;
mod strip_js_comments;
mod unquote_specifier;
mod without_jsdoc_prefixes;
pub use extract_import_mappings::extract_import_mappings;
pub use extract_re_exports::extract_re_exports;
pub(crate) use python_star_exports::python_star_exports;
#[cfg(test)]
mod extract_import_mappings_tests;
#[cfg(test)]
mod extract_java_imports_tests;
#[cfg(test)]
mod extract_python_imports_tests;
#[cfg(test)]
mod extract_python_path_imports_tests;
#[cfg(test)]
mod extract_python_re_exports_tests;
#[cfg(test)]
mod extract_re_exports_tests;
#[cfg(test)]
mod extract_require_mappings_tests;
#[cfg(test)]
mod ident_end_tests;
#[cfg(test)]
mod is_id_continue_tests;
#[cfg(test)]
mod js_space_tests;
#[cfg(test)]
mod parse_braced_list_tests;
#[cfg(test)]
mod parse_specifier_tests;
#[cfg(test)]
mod python_from_imports_tests;
#[cfg(test)]
mod python_star_exports_tests;
#[cfg(test)]
mod split_specifier_list_tests;
#[cfg(test)]
mod strip_js_comments_tests;
#[cfg(test)]
mod unquote_specifier_tests;
#[cfg(test)]
mod without_jsdoc_prefixes_tests;
